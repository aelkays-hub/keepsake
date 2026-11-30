// Read registration with AI (ADR-060) in an item menu (grid, details,
// viewer): which AIs have a key, asked again each time a menu opens so a
// key saved in Settings shows at once, and the menu items for one item.

import { useCallback, useEffect, useState } from "react";

import { api } from "../api";
import { cloudReadEntries, type CloudChoice } from "../aircraftCloud";
import { useUi } from "../state";
import type { MenuItem } from "./ContextMenu";

/** The item a menu is open on. */
interface Item {
  id: string;
  name: string | null;
  kind: string;
}

export function useCloudRead(): {
  /** Ask again which AIs have a key (call when a menu opens). */
  refresh: () => void;
  /** The entries for `item`, with `count` items in what the menu acts on. */
  items: (count: number, item: Item | undefined) => MenuItem[];
} {
  const { dispatch } = useUi();
  const [choices, setChoices] = useState<CloudChoice[]>([]);
  const refresh = useCallback(() => {
    api
      .aiCloudInfo()
      .then((info) =>
        setChoices(
          info.providers.map((p) => ({
            id: p.id,
            name: p.name,
            hasKey: p.hasKey,
            model: p.models.find((m) => m.id === p.model)?.name,
          })),
        ),
      )
      .catch(() => setChoices([]));
  }, []);
  useEffect(refresh, [refresh]);
  const items = (count: number, item: Item | undefined): MenuItem[] =>
    cloudReadEntries(count, item?.kind, choices).map((e) => ({
      label: e.label,
      title: e.title,
      disabled: e.disabled,
      testId: e.testId,
      // First the photographer's hint (CloudHintDialog), then the read.
      run: () => {
        const p = choices.find((c) => c.id === e.provider);
        if (item && p)
          dispatch({
            t: "cloudHint",
            ask: {
              photo: item.id,
              provider: p.id,
              providerName: p.name,
              title: item.name ?? "this photo",
            },
          });
      },
    }));
  return { refresh, items };
}
