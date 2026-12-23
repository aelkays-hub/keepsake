// The inspector's Picture of a picture for one photo (ADR-080): mark it as
// one, and when the original was taken. The photo's own date never changes.

import { useEffect, useState } from "react";

import { api } from "../api";
import type { PrintAnswerDto } from "../bindings/PrintAnswerDto";
import { TakenBox } from "./TakenBox";

export function PrintBlock({ id }: { id: string }) {
  const [a, setA] = useState<PrintAnswerDto | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  useEffect(() => {
    let live = true;
    setA(null);
    setProblem(null);
    api
      .printsOfPhoto(id)
      .then((x) => live && setA(x))
      .catch((e) => live && setProblem(String(e)));
    return () => {
      live = false;
    };
  }, [id]);
  const answer = (print: boolean | null, taken: string | null) => {
    setProblem(null);
    api
      .printsAnswer([id], print, taken)
      .then(() => api.printsOfPhoto(id))
      .then(setA)
      .catch((e) => setProblem(String(e)));
  };
  if (!a && !problem) return null;
  return (
    <div className="block" data-testid="print-block">
      {a?.print ? (
        <>
          <p className="muted">Picture of a picture. The original was taken:</p>
          <TakenBox
            key={id}
            value={a.taken}
            label="When the original was taken"
            onSave={(t) => answer(true, t)}
          />
          <button className="link" onClick={() => answer(false, null)} data-testid="print-not">
            It is not one
          </button>
        </>
      ) : (
        a && (
          <button
            onClick={() => answer(true, null)}
            title="This photo shows a print, a framed photo, an album page or a scan"
            data-testid="print-mark"
          >
            Picture of a picture
          </button>
        )
      )}
      {problem && (
        <p className="error" role="alert">
          {problem}
        </p>
      )}
    </div>
  );
}
