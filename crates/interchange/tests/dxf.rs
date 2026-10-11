use pattern_domain::units::boundary::LengthUnit;
use pattern_interchange::*;

fn dxf(body: &str) -> Vec<u8> {
    body.lines()
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("\n")
        .into_bytes()
}

/// One block "FRONT" with a closed square perimeter, a notch, grain and name; inserted once.
fn sample(insunits: Option<i64>, extra_block: &str, extra_entities: &str) -> Vec<u8> {
    let header = insunits.map_or(String::new(), |u| format!("9\n$INSUNITS\n70\n{u}\n"));
    dxf(&format!(
        "0\nSECTION\n2\nHEADER\n{header}0\nENDSEC\n\
         0\nSECTION\n2\nBLOCKS\n0\nBLOCK\n8\n0\n2\nFRONT\n10\n0\n20\n0\n\
         0\nLWPOLYLINE\n8\nPCAD_PERIMETER\n90\n4\n70\n1\n10\n0\n20\n0\n10\n100\n20\n0\n10\n100\n20\n200\n10\n0\n20\n200\n\
         0\nPOINT\n8\nPCAD_NOTCH\n10\n100\n20\n100\n\
         0\nLINE\n8\nPCAD_GRAIN\n10\n50\n20\n20\n11\n50\n21\n180\n\
         0\nTEXT\n8\nPCAD_TEXT\n10\n50\n20\n20\n40\n5\n1\nPIECE_NAME:Front leg\n\
         {extra_block}0\nENDBLK\n0\nENDSEC\n\
         0\nSECTION\n2\nENTITIES\n0\nINSERT\n8\n0\n2\nFRONT\n10\n0\n20\n0\n{extra_entities}0\nENDSEC\n0\nEOF\n"
    ))
}

fn policy(units: Option<LengthUnit>) -> ImportPolicy {
    ImportPolicy {
        units,
        grouping: Grouping::ByBlock,
    }
}

fn codes(r: &InspectionReport) -> Vec<(&'static str, bool)> {
    r.ambiguities.iter().map(|a| (a.code, a.blocking)).collect()
}

#[test]
fn parses_blocks_inserts_and_header() {
    let doc = parse(&sample(Some(4), "", ""), &DxfLimits::default()).unwrap();
    assert_eq!(doc.header.insunits, Some(4));
    assert_eq!(doc.blocks.len(), 1);
    assert_eq!(doc.blocks[0].entities.len(), 4);
    assert!(matches!(&doc.entities[0], NeutralEntity::Insert { block, .. } if block == "FRONT"));
    let r = inspect(&doc, policy(None), &pcad_neutral());
    assert!(r.importable, "{:?}", r.ambiguities);
    let p = &r.pieces[0];
    assert_eq!(p.name.as_deref(), Some("Front leg"));
    assert_eq!((p.counts.notch, p.counts.grain), (1, 1));
    let per = p.perimeter.as_ref().unwrap();
    assert!(per.closed && per.vertex_count == 4 && (per.length_mm.unwrap() - 600.0).abs() < 1e-9);
}

#[test]
fn units_are_never_guessed() {
    let doc = parse(&sample(None, "", ""), &DxfLimits::default()).unwrap();
    let r = inspect(&doc, policy(None), &pcad_neutral());
    assert!(!r.importable && codes(&r).contains(&("units_unresolved", true)));
    assert!(r.pieces[0].perimeter.as_ref().unwrap().length_mm.is_none());
    let r = inspect(&doc, policy(Some(LengthUnit::Centimetre)), &pcad_neutral());
    assert!(r.importable);
    assert!((r.pieces[0].perimeter.as_ref().unwrap().length_mm.unwrap() - 6000.0).abs() < 1e-9);
    // Unknown header code is unresolved, not assumed.
    let doc = parse(&sample(Some(0), "", ""), &DxfLimits::default()).unwrap();
    assert!(
        codes(&inspect(&doc, policy(None), &pcad_neutral())).contains(&("units_unresolved", true))
    );
    // Explicit choice that conflicts with the header is visible.
    let doc = parse(&sample(Some(1), "", ""), &DxfLimits::default()).unwrap();
    let r = inspect(&doc, policy(Some(LengthUnit::Millimetre)), &pcad_neutral());
    assert!(codes(&r).contains(&("units_conflict", false)) && r.importable);
}

#[test]
fn grouping_and_layer_ambiguities_block_import() {
    let p = pcad_neutral();
    let loose = parse(
        &sample(
            Some(4),
            "",
            "0\nLINE\n8\nPCAD_INTERNAL\n10\n0\n20\n0\n11\n1\n21\n1\n",
        ),
        &DxfLimits::default(),
    )
    .unwrap();
    assert!(codes(&inspect(&loose, policy(None), &p)).contains(&("loose_entities", true)));
    let odd = parse(
        &sample(Some(4), "0\nLINE\n8\nCUT\n10\n0\n20\n0\n11\n1\n21\n1\n", ""),
        &DxfLimits::default(),
    )
    .unwrap();
    assert!(codes(&inspect(&odd, policy(None), &p)).contains(&("unmapped_layers", true)));
    let twice = parse(
        &sample(Some(4), "", "0\nINSERT\n8\n0\n2\nFRONT\n10\n0\n20\n0\n"),
        &DxfLimits::default(),
    )
    .unwrap();
    assert!(codes(&inspect(&twice, policy(None), &p)).contains(&("repeated_insert", true)));
    let rotated = parse(&sample(Some(4), "", ""), &DxfLimits::default()).unwrap();
    let mut rotated = rotated;
    if let NeutralEntity::Insert { rotation_deg, .. } = &mut rotated.entities[0] {
        *rotation_deg = 90.0;
    }
    assert!(codes(&inspect(&rotated, policy(None), &p)).contains(&("transformed_insert", true)));
    let unnamed = String::from_utf8(sample(Some(4), "", ""))
        .unwrap()
        .replace("PIECE_NAME:Front leg", "NOTE:x");
    let r = inspect(
        &parse(unnamed.as_bytes(), &DxfLimits::default()).unwrap(),
        policy(None),
        &p,
    );
    assert!(codes(&r).contains(&("piece_name_fallback", false)));
    let open = String::from_utf8(sample(Some(4), "", ""))
        .unwrap()
        .replace("70\n1\n10\n0", "70\n0\n10\n0");
    assert!(codes(&inspect(
        &parse(open.as_bytes(), &DxfLimits::default()).unwrap(),
        policy(None),
        &p
    ))
    .contains(&("open_perimeter", true)));
}

#[test]
fn hostile_input_fails_with_typed_errors() {
    let l = DxfLimits::default();
    assert_eq!(
        parse(b"AutoCAD Binary DXF\r\n\x1a\0", &l),
        Err(DxfError::Binary)
    );
    assert!(matches!(
        parse(b"0\nSECTION\n2\nENTITIES\n0\nENDSEC\n", &l),
        Err(DxfError::Truncated)
    ));
    assert!(matches!(
        parse(b"zero\nSECTION\n", &l),
        Err(DxfError::BadGroupCode { line: 1 })
    ));
    assert!(matches!(
        parse(
            b"0\nSECTION\n2\nENTITIES\n0\nPOINT\n10\nNaN\n20\n0\n0\nENDSEC\n0\nEOF\n",
            &l
        ),
        Err(DxfError::BadNumber { .. })
    ));
    assert!(matches!(
        parse(
            b"0\nSECTION\n2\nENTITIES\n0\nVERTEX\n0\nENDSEC\n0\nEOF\n",
            &l
        ),
        Err(DxfError::Structure(_))
    ));
    let tight = DxfLimits {
        max_entities: 2,
        ..l
    };
    assert_eq!(
        parse(&sample(Some(4), "", ""), &tight),
        Err(DxfError::Budget("entities"))
    );
    assert_eq!(
        parse(&[b' '; 100], &DxfLimits { max_bytes: 10, ..l }),
        Err(DxfError::TooLarge)
    );
    let unsupported = parse(
        &sample(
            Some(4),
            "0\nCIRCLE\n8\nPCAD_INTERNAL\n10\n0\n20\n0\n40\n5\n",
            "",
        ),
        &l,
    )
    .unwrap();
    assert_eq!(unsupported.unsupported.get("CIRCLE"), Some(&1));
    let latin1: Vec<u8> = String::from_utf8(sample(Some(4), "", ""))
        .unwrap()
        .replace("Front leg", "Front l\u{e9}g")
        .into_bytes();
    let mut latin1 = latin1;
    let pos = latin1.windows(2).position(|w| w == [0xC3, 0xA9]).unwrap();
    latin1.splice(pos..pos + 2, [0xE9]);
    assert!(!parse(&latin1, &l).unwrap().warnings.is_empty());
}

#[test]
fn deterministic_garbage_never_panics() {
    let mut x: u64 = 0x2545_F491_4F6C_DD1D;
    let base = sample(Some(4), "", "");
    for _ in 0..3000 {
        let mut b = base.clone();
        for _ in 0..8 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let i = (x as usize) % b.len();
            b[i] = (x >> 32) as u8;
        }
        let cut = (x as usize) % (b.len() + 1);
        if let Ok(doc) = parse(&b[..cut], &DxfLimits::default()) {
            let _ = inspect(&doc, policy(None), &pcad_neutral());
        }
    }
}
