// Says once that an automatic database backup (ADR-088) could not be made:
// its drive is not connected, or it failed.

import { useEffect, useState } from "react";

import { events } from "../api";

export function LibraryBackupBanner() {
  const [problem, setProblem] = useState<string | null>(null);
  useEffect(() => {
    const off = events.libraryBackupProblem(setProblem);
    return () => void off.then((f) => f());
  }, []);
  if (!problem) return null;
  return (
    <div className="crash-banner" role="alert" data-testid="lb-banner">
      <div className="grow">
        <strong>Your database (names, tags, dates) was not backed up.</strong>{" "}
        <span className="muted">{problem}</span>
      </div>
      <button onClick={() => setProblem(null)}>Dismiss</button>
    </div>
  );
}
