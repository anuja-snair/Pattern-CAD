use pattern_domain::{DeterministicIdSource, PatternProject, RevisionId, ToleranceProfile};
use pattern_pattx::{package_bytes, PackageExtras, WriteOptions};
use pattern_sync::*;

fn pkg(p: &PatternProject) -> Vec<u8> {
    package_bytes(
        p,
        &PackageExtras::default(),
        &ToleranceProfile::synthetic_dev(),
        &WriteOptions {
            created_at: "2026-10-11T00:00:00Z".into(),
        },
    )
    .unwrap()
}

/// base → child_a, base → child_b (offline edits on two machines).
fn revisions() -> (PatternProject, PatternProject, PatternProject) {
    let base = pattern_mtm::synthetic::mock_trouser_base();
    let mut ids = DeterministicIdSource::new("sync-test");
    let child = |name: &str, ids: &mut DeterministicIdSource| {
        let mut c = base.clone();
        c.parent_revision_id = Some(base.revision_id);
        c.revision_id = RevisionId::generate(ids);
        c.name = name.into();
        c
    };
    let a = child("edit A", &mut ids);
    let b = child("edit B", &mut ids);
    (base, a, b)
}

fn tmp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("pattern-sync-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

fn store(dir: &std::path::Path, p: &PatternProject) -> SyncStore {
    SyncStore::open(dir, &p.tenant_id.to_string(), &p.project_id.to_string()).unwrap()
}

fn accepted(heads: &[&PatternProject]) -> PushOutcome {
    PushOutcome::Accepted {
        server_status: "working".into(),
        branch_point: false,
        heads: heads.iter().map(|p| p.revision_id.to_string()).collect(),
    }
}

#[test]
fn offline_edits_queue_and_push_parents_first() {
    let (base, a, _) = revisions();
    let dir = tmp("order");
    let mut s = store(&dir, &base);
    // Offline: the child is saved first, then its parent is queued.
    s.enqueue(&pkg(&a), &[], 1).unwrap();
    s.enqueue(&pkg(&base), &[], 2).unwrap();
    let first = s.next_push(10).unwrap().unwrap();
    assert_eq!(first.revision_id, base.revision_id.to_string());
    assert_eq!(first.expected_parent, "none");
    assert!(
        s.next_push(10).unwrap().is_none(),
        "child waits for its parent"
    );
    s.complete(&first.revision_id, accepted(&[&base]), 11)
        .unwrap();
    let second = s.next_push(12).unwrap().unwrap();
    assert_eq!(
        (second.revision_id.as_str(), second.expected_parent.as_str()),
        (
            a.revision_id.to_string().as_str(),
            base.revision_id.to_string().as_str()
        )
    );
    assert_eq!(sha256_hex(&second.bytes), second.sha256);
    s.complete(&second.revision_id, accepted(&[&a]), 13)
        .unwrap();
    let st = s.status();
    assert_eq!((st.queued, st.synced, st.diverged), (0, 2, false));
}

#[test]
fn transient_failures_back_off_and_survive_restart() {
    let (base, _, _) = revisions();
    let dir = tmp("restart");
    let mut s = store(&dir, &base);
    s.enqueue(&pkg(&base), &[], 0).unwrap();
    let r = s.next_push(100).unwrap().unwrap();
    s.complete(
        &r.revision_id,
        PushOutcome::Transient {
            detail: "offline".into(),
        },
        100,
    )
    .unwrap();
    assert!(
        s.next_push(101).unwrap().is_none(),
        "backoff holds the retry"
    );
    assert_eq!(s.status().next_retry_at, Some(100 + backoff(1)));
    let r = s.next_push(100 + backoff(1)).unwrap().unwrap();
    assert_eq!(r.attempt, 2);
    // Crash while in flight: after reopening it stays in flight until the lease
    // expires, then it is sent again (the server replays); nothing is lost.
    let sent_at = 100 + backoff(1);
    drop(s);
    let mut s = store(&dir, &base);
    assert_eq!(s.status().in_flight, 1);
    assert!(s.next_push(sent_at + 1).unwrap().is_none());
    let r = s.next_push(sent_at + IN_FLIGHT_LEASE_S).unwrap().unwrap();
    assert_eq!(r.attempt, 3);
    s.complete(&r.revision_id, accepted(&[&base]), 10_001)
        .unwrap();
    assert_eq!(s.status().synced, 1);
}

#[test]
fn conflicts_and_rejections_keep_the_work() {
    let (base, a, b) = revisions();
    let dir = tmp("conflict");
    let mut s = store(&dir, &base);
    for p in [&base, &a, &b] {
        s.enqueue(&pkg(p), &[], 0).unwrap();
    }
    let r = s.next_push(1).unwrap().unwrap();
    s.complete(&r.revision_id, accepted(&[&base]), 1).unwrap();
    let r = s.next_push(1).unwrap().unwrap();
    s.complete(&r.revision_id, accepted(&[&a]), 1).unwrap();
    let r = s.next_push(1).unwrap().unwrap();
    // Server: second child of the same parent → visible branch (accepted, two heads).
    s.complete(
        &r.revision_id,
        PushOutcome::Accepted {
            server_status: "working".into(),
            branch_point: true,
            heads: vec![a.revision_id.to_string(), b.revision_id.to_string()],
        },
        1,
    )
    .unwrap();
    assert!(s.status().diverged);
    // A refused push is a conflict (person merges) or rejection — the object stays.
    let mut merged = a.clone();
    merged.parent_revision_id = Some(a.revision_id);
    merged.revision_id = RevisionId::generate(&mut DeterministicIdSource::new("merge"));
    s.enqueue(&pkg(&merged), &[b.revision_id.to_string()], 2)
        .unwrap();
    let r = s.next_push(3).unwrap().unwrap();
    assert_eq!(r.resolves, b.revision_id.to_string());
    let st = s
        .complete(
            &r.revision_id,
            PushOutcome::Refused {
                http_status: 409,
                code: "parent_mismatch".into(),
            },
            3,
        )
        .unwrap();
    assert!(matches!(st, EntryState::Conflict { .. }));
    assert!(s.object(&r.sha256).is_ok(), "conflicting work stays cached");
    s.retry(&r.revision_id).unwrap();
    let r = s.next_push(4).unwrap().unwrap();
    let st = s
        .complete(
            &r.revision_id,
            PushOutcome::Refused {
                http_status: 422,
                code: "package_invalid".into(),
            },
            4,
        )
        .unwrap();
    assert!(matches!(st, EntryState::Rejected { .. }));
    assert_eq!(s.local_revisions().len(), 4);
    assert_eq!(s.status().rejected, vec![merged.revision_id.to_string()]);
}

#[test]
fn remote_cache_is_verified_and_wrong_project_is_refused() {
    let (base, a, _) = revisions();
    let dir = tmp("remote");
    let mut s = store(&dir, &base);
    let bytes = pkg(&a);
    let remote = RemoteRevision {
        revision_id: a.revision_id.to_string(),
        parent_revision_id: None,
        sha256: sha256_hex(&bytes),
        status: "working".into(),
    };
    s.apply_remote(&[remote], &[a.revision_id.to_string()], Some("c1".into()))
        .unwrap();
    assert_eq!(
        s.status().missing_remote_objects,
        vec![a.revision_id.to_string()]
    );
    let mut bad = bytes.clone();
    let n = bad.len() / 2;
    bad[n] ^= 1;
    assert!(matches!(
        s.cache_remote(&a.revision_id.to_string(), &bad),
        Err(SyncError::CorruptObject(_))
    ));
    s.cache_remote(&a.revision_id.to_string(), &bytes).unwrap();
    assert!(s.status().missing_remote_objects.is_empty());
    assert_eq!(s.state().cursor.as_deref(), Some("c1"));
    let mut other = base.clone();
    other.project_id =
        pattern_domain::ProjectId::generate(&mut DeterministicIdSource::new("other"));
    assert!(matches!(
        s.enqueue(&pkg(&other), &[], 0),
        Err(SyncError::WrongProject { .. })
    ));
    assert!(matches!(
        s.enqueue(b"junk", &[], 0),
        Err(SyncError::InvalidPackage(_))
    ));
    // A tampered cached object is detected on read.
    let sha = sha256_hex(&bytes);
    std::fs::write(
        dir.join("objects").join(format!("{sha}.pattx")),
        b"tampered",
    )
    .unwrap();
    assert!(matches!(s.object(&sha), Err(SyncError::CorruptObject(_))));
}
