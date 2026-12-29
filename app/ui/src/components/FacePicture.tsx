// The whole photo a face in Report → Faces is from (ADR-068), over the
// report, with that face outlined; or a photo in Report → Pictures of
// pictures (ADR-080), with nothing outlined. The report stays open underneath, so
// Back to report (or Esc) comes back to the same ticks, groups and place.

import { useEffect, useRef, useState } from "react";

import { leaveBox, useFocusTrap } from "../a11y";
import { fileUrl, type FaceDto } from "../api";
import * as fmt from "../format";
import { usePreview } from "../preview";

type Shown = Pick<FaceDto, "photo" | "thumb" | "pw" | "ph">;
type Box = Pick<FaceDto, "x" | "y" | "w" | "h">;

export function FacePicture({
  face,
  side,
  backTo = "report",
  onClose,
}: {
  face: Shown & (Box | Partial<Record<keyof Box, undefined>>);
  /** Beside the photo: to edit it. */
  side?: React.ReactNode;
  /** Where it was shown from, for the way back. */
  backTo?: string;
  onClose: () => void;
}) {
  // The thumbnail shows until there is a preview.
  const { details: d, problem } = usePreview(face.photo);
  const root = useRef<HTMLDivElement>(null);
  const back = useRef<HTMLButtonElement>(null);
  useFocusTrap(root);
  useEffect(() => back.current?.focus(), []);

  const src = fileUrl(d?.preview ?? face.thumb);
  // The picture's own shape: the size recorded with a face can be a guess.
  const [shape, setShape] = useState({ w: face.pw, h: face.ph });
  useEffect(() => {
    if (!src) return;
    const img = new Image();
    img.onload = () => setShape({ w: img.naturalWidth, h: img.naturalHeight });
    img.src = src;
    return () => {
      img.onload = null;
    };
  }, [src]);
  const name = d?.name ?? "Photo";
  return (
    <div
      ref={root}
      className={`viewer face-picture${side ? " with-side" : ""}`}
      role="dialog"
      aria-modal="true"
      aria-label={face.x === undefined ? "The photo" : "The photo this face is in"}
      tabIndex={-1}
      onKeyDown={(e) => {
        if (e.key !== "Escape") return;
        e.preventDefault();
        e.stopPropagation();
        leaveBox();
        onClose();
      }}
      data-testid="face-picture"
    >
      <header className="viewer-bar">
        <button
          ref={back}
          onClick={onClose}
          title={`Back to ${backTo} (Esc)`}
          data-testid="face-back"
        >
          ← Back to {backTo}
        </button>
        <span className="viewer-name" data-testid="face-picture-name">
          {d?.name ?? ""}
        </span>
        <span className="muted">{d && (d.captured ? fmt.dateTime(d.captured) : "No date")}</span>
        {d && !d.online && <span className="muted">Its drive is unplugged</span>}
        {problem && (
          <span className="error" role="alert">
            {problem}
          </span>
        )}
      </header>
      <div className="face-picture-stage">
        {src ? (
          // Drawn at the picture's own shape, as big as fits, so that the
          // outline (0–1 of the picture) lands on the face.
          <svg
            viewBox={`0 0 ${shape.w} ${shape.h}`}
            role="img"
            aria-label={face.x === undefined ? name : `${name}, the face outlined`}
          >
            <image
              href={src}
              width={shape.w}
              height={shape.h}
              preserveAspectRatio="none"
              data-testid="face-picture-image"
            />
            {face.x !== undefined && (
              <rect
                x={face.x * shape.w}
                y={face.y * shape.h}
                width={face.w * shape.w}
                height={face.h * shape.h}
                className="face-outline"
                data-testid="face-picture-outline"
              />
            )}
          </svg>
        ) : (
          <p className="muted">This photo has no picture to show yet.</p>
        )}
      </div>
      {side && (
        <aside className="face-picture-side" aria-label="Edit this photo">
          {side}
        </aside>
      )}
    </div>
  );
}
