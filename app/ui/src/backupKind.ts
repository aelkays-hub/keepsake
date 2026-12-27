// Which kind of backup the Backup screen shows: the one last shown, or the
// one a button in Settings asked for.

export type BackupKind = "photos" | "database";

let shown: BackupKind = "photos";

export const backupKind = () => shown;

export function showBackupKind(k: BackupKind) {
  shown = k;
}
