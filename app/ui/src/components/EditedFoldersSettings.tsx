// Settings → Edited photos folders (ADR-071): where Camera Raw, Photoshop
// or Topaz Photo save the JPGs they make from RAWs, when that is not
// beside the RAW. A JPG there takes the keywords, rating and label of the
// RAW it was made from, matched by name and by the moment it was taken.

import { useEffect, useState } from "react";

import { api, pickFolder } from "../api";

export function EditedFoldersSettings() {
  const [folders, setFolders] = useState<string[] | null>(null);
  const [said, setSaid] = useState<string | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  useEffect(() => {
    api
      .editedFolders()
      .then(setFolders)
      .catch((e) => setProblem(String(e)));
  }, []);

  const scan = (path: string, line: string) => {
    setProblem(null);
    setSaid(null);
    api
      .editedFolderAdd(path)
      .then((f) => {
        setFolders(f);
        setSaid(line);
      })
      .catch((e) => setProblem(String(e)));
  };
  const add = async () => {
    const path = await pickFolder("Folder where your edited JPGs are saved");
    if (path)
      scan(path, `Scanning ${path}: its JPGs take the keywords of the RAWs they were made from.`);
  };
  const remove = (path: string) => {
    setProblem(null);
    setSaid(null);
    api
      .editedFolderRemove(path)
      .then(setFolders)
      .catch((e) => setProblem(String(e)));
  };

  return (
    <div className="card" data-testid="edited-folders">
      <h2>Edited photos folders</h2>
      <p className="muted">
        If Camera Raw, Photoshop or Topaz Photo save your edited JPGs in another folder than the
        RAW, add that folder here. Keepsake watches it, and each JPG takes the keywords, rating and
        label of the RAW it was made from: same name (<code>A7405195.jpg</code>, or with what Topaz
        adds, <code>A7405195-denoise.jpg</code>) and taken at the same moment with the same camera.
        When two RAWs fit equally, nothing is copied.
      </p>
      {folders && folders.length === 0 && (
        <p className="muted" data-testid="edited-none">
          No edited photos folder yet.
        </p>
      )}
      {folders && folders.length > 0 && (
        <ul className="edited-folders" data-testid="edited-list">
          {folders.map((f) => (
            <li key={f} className="row" data-testid="edited-folder">
              <span className="grow">{f}</span>
              <button
                onClick={() =>
                  scan(f, `Scanning ${f} again: new matches take their RAW's keywords.`)
                }
                title="Scan the folder again and match its JPGs with their RAWs"
                data-testid="edited-match"
              >
                Match now
              </button>
              <button onClick={() => remove(f)} data-testid="edited-remove">
                Remove
              </button>
            </li>
          ))}
        </ul>
      )}
      <button onClick={() => void add()} data-testid="edited-add">
        Add folder…
      </button>
      {said && (
        <p role="status" data-testid="edited-said">
          {said}
        </p>
      )}
      {problem && (
        <p className="error" role="alert">
          {problem}
        </p>
      )}
    </div>
  );
}
