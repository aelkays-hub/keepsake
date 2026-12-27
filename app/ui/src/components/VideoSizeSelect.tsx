// How big a video is (ADR-089), beside the button that makes it.

import type { VideoSize } from "../api";

export function VideoSizeSelect({
  size,
  onSize,
  testid,
  disabled,
}: {
  size: VideoSize;
  onSize: (s: VideoSize) => void;
  testid: string;
  disabled?: boolean;
}) {
  return (
    <label title="4K shows more detail on a big or sharp screen. It takes longer to make and the file is bigger">
      Size{" "}
      <select
        value={size}
        disabled={disabled}
        onChange={(e) => onSize(e.target.value as VideoSize)}
        data-testid={testid}
      >
        <option value="hd">HD</option>
        <option value="4k">4K</option>
      </select>
    </label>
  );
}
