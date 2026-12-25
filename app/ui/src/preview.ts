// A photo's details and its preview, for showing it big outside the viewer.

import { useEffect, useState } from "react";

import { api, type Details } from "./api";

/** The details of `photo`, looked up again after each edit (`revision`).
 * With no preview yet it is made, and looked for again. */
export function usePreview(
  photo: string,
  revision = 0,
): { details: Details | null; problem: string | null } {
  const [d, setD] = useState<Details | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  useEffect(() => {
    let live = true;
    api
      .details(photo)
      .then((x) => {
        if (!live) return;
        setD(x);
        setProblem(null);
      })
      .catch((e) => live && setProblem(String(e)));
    return () => {
      live = false;
    };
  }, [photo, revision]);
  useEffect(() => {
    if (!d || !d.online || d.preview) return;
    void api.renderSetVisible([d.id]).catch(() => undefined);
    const t = setInterval(() => {
      api
        .details(d.id)
        .then((x) => x.preview && setD(x))
        .catch(() => undefined);
    }, 2000);
    return () => clearInterval(t);
  }, [d]);
  // Another photo's, until this one's arrive.
  return { details: d?.id === photo ? d : null, problem };
}
