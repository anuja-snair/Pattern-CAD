export function StatusBar({ online, dirty, message }: { online: boolean; dirty: boolean; message: string }) {
  return (
    <footer className="statusbar" role="status" aria-live="polite">
      <span className={online ? "pill ok" : "pill warn"}>{online ? "Online" : "Offline — changes stay local"}</span>
      <span className={dirty ? "pill warn" : "pill"}>{dirty ? "Unsaved changes" : "Saved"}</span>
      <span className="pill">Units: mm</span>
      <span className="message">{message}</span>
    </footer>
  );
}
