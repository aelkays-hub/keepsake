// The main window: toolbar, sidebar · main area · inspector, status bar.

import { useEffect, useState } from "react";

import { api, type AppInfo } from "./api";
import { AboutScreen } from "./components/AboutScreen";
import { HelpScreen } from "./components/HelpScreen";
import { AiJobWindow } from "./components/AiJobWindow";
import { AircraftReviewWindow } from "./components/AircraftReviewWindow";
import { CloudHintDialog } from "./components/CloudHintDialog";
import { RouteFillWindow } from "./components/RouteFillWindow";
import { FlickrWindow } from "./components/FlickrWindow";
import { RouteWindow } from "./components/RouteWindow";
import { EditAdviceWindow } from "./components/EditAdviceWindow";
import { FaceVideoWindow } from "./components/FaceVideoWindow";
import { NameFindWindow } from "./components/NameFindWindow";
import { BackupScreen } from "./components/BackupScreen";
import { KnownFacesBanner } from "./components/KnownFacesBanner";
import { MatchFacesScreen } from "./components/MatchFacesScreen";
import { NamesScreen } from "./components/NamesScreen";
import { PlaceLocationsScreen } from "./components/PlaceLocationsScreen";
import { LibraryBackupBanner } from "./components/LibraryBackupBanner";
import { CalendarView } from "./components/CalendarView";
import { CrashBanner } from "./components/CrashBanner";
import { DetailsView } from "./components/DetailsView";
import { AircraftVideosScreen } from "./components/AircraftVideosScreen";
import { BurstVideosScreen } from "./components/BurstVideosScreen";
import { DuplicatesScreen } from "./components/DuplicatesScreen";
import { FirstRun } from "./components/FirstRun";
import { FoldersScreen } from "./components/FoldersScreen";
import { GridView } from "./components/GridView";
import { Inspector } from "./components/Inspector";
import { FlightMatchingScreen } from "./components/FlightMatchingScreen";
import { ReportScreen } from "./components/ReportScreen";
import { SettingsScreen } from "./components/SettingsScreen";
import { Sidebar } from "./components/Sidebar";
import { SplitFacesScreen } from "./components/SplitFacesScreen";
import { StatusBar } from "./components/StatusBar";
import { TimeShiftDialog } from "./components/TimeShiftDialog";
import { Toolbar } from "./components/Toolbar";
import { Viewer } from "./components/Viewer";
import * as fmt from "./format";
import * as sel from "./selection";
import { UiProvider, useUi } from "./state";
import { DAY_KEY, dayJumpWay } from "./dayJump";
import { understoodLine } from "./ask";

function Heading() {
  const { s, dispatch } = useUi();
  const { year, month, day } = s.cal;
  let title: React.ReactNode = "All items";
  if (s.section.kind === "calendar") {
    title =
      day !== null && year !== null && month !== null ? (
        <>
          <button
            onClick={() => dispatch({ t: "cal", cal: { year: null, month: null, day: null } })}
          >
            Calendar
          </button>
          {" › "}
          <button onClick={() => dispatch({ t: "cal", cal: { year, month: null, day: null } })}>
            {year}
          </button>
          {" › "}
          <button onClick={() => dispatch({ t: "cal", cal: { year, month, day: null } })}>
            {fmt.monthName(month)}
          </button>
          {` › ${day}`}
        </>
      ) : (
        "Calendar"
      );
  } else if (s.section.kind === "report" && s.section.ask) {
    // A question asked in plain English (ADR-064).
    const a = s.section.ask;
    return (
      <div className="ask-heading">
        <h1 className="heading" data-testid="heading">
          Ask › “{s.section.title}”
        </h1>
        <p className="muted small" data-testid="ask-understood">
          {understoodLine(a)}
          {a.note && <span className="ask-note"> {a.note}</span>}
        </p>
      </div>
    );
  } else if (s.section.kind === "report" && s.section.fromTree) {
    title = s.section.title;
  } else if (s.section.kind === "report" && s.section.airVideos) {
    // The photos an aircraft video cannot use (ADR-090).
    return (
      <div className="heading-row">
        <h1 className="heading" data-testid="heading">
          {s.section.title}
        </h1>
        <button
          onClick={() => dispatch({ t: "screen", screen: "aircraft-videos" })}
          title="Aircraft videos as you left it"
          data-testid="air-back"
        >
          ← Back to aircraft videos
        </button>
      </div>
    );
  } else if (s.section.kind === "report" && s.section.places) {
    // The photos of a place, or of a spot in it (ADR-106).
    return (
      <div className="heading-row">
        <h1 className="heading" data-testid="heading">
          {s.section.title}
        </h1>
        <button
          onClick={() => dispatch({ t: "screen", screen: "place-locations" })}
          title="Place locations, at the same place"
          data-testid="places-back"
        >
          ← Back to place locations
        </button>
      </div>
    );
  } else if (s.section.kind === "report" && s.section.names) {
    title = (
      <>
        <button onClick={() => dispatch({ t: "screen", screen: "names" })}>Names</button>
        {` › ${s.section.title}`}
      </>
    );
  } else if (s.section.kind === "report") {
    title = (
      <>
        <button onClick={() => dispatch({ t: "screen", screen: "report" })}>Report</button>
        {` › ${s.section.title}`}
      </>
    );
  } else if ("title" in s.section) {
    title = s.section.title;
  }
  // Show its day from Flight matching's review: a way back in plain sight.
  if (s.tree === "date" && s.dayJump?.from === "flights")
    return (
      <div className="heading-row">
        <h1 className="heading" data-testid="heading">
          {title}
        </h1>
        <button
          onClick={() => dispatch({ t: "backFromDay" })}
          title={`The flight matching review as you left it (${DAY_KEY})`}
          data-testid="day-back"
        >
          ← Back to flight matching
        </button>
      </div>
    );
  return (
    <h1 className="heading" data-testid="heading">
      {title}
    </h1>
  );
}

function Main() {
  const { s, dispatch } = useUi();
  // Enter or double-click on an item: the full-screen viewer.
  const open = (i: number) => {
    dispatch({ t: "sel", sel: sel.has(s.sel, i) ? { ...s.sel, focus: i } : sel.only(i) });
    dispatch({ t: "viewer", open: true });
  };
  if (s.screen === "folders")
    return (
      <main className="main screen-main" aria-label="Folders">
        <FoldersScreen />
      </main>
    );
  if (s.screen === "duplicates")
    return (
      <main className="main screen-main" aria-label="Duplicates">
        <DuplicatesScreen />
      </main>
    );
  if (s.screen === "match-faces")
    return (
      <main className="main screen-main" aria-label="Match faces">
        <MatchFacesScreen />
      </main>
    );
  if (s.screen === "split-faces" && s.splitName)
    return (
      <main className="main screen-main" aria-label="Split into people">
        <SplitFacesScreen key={s.splitName} name={s.splitName} />
      </main>
    );
  if (s.screen === "place-locations")
    return (
      <main className="main screen-main" aria-label="Place locations">
        <PlaceLocationsScreen />
      </main>
    );
  if (s.screen === "names")
    return (
      <main className="main screen-main" aria-label="Names">
        <NamesScreen />
      </main>
    );
  if (s.screen === "aircraft-videos")
    return (
      <main className="main screen-main" aria-label="Aircraft videos">
        <AircraftVideosScreen />
      </main>
    );
  if (s.screen === "bursts")
    return (
      <main className="main screen-main" aria-label="Burst videos">
        <BurstVideosScreen />
      </main>
    );
  if (s.screen === "backup")
    return (
      <main className="main screen-main" aria-label="Backup">
        <BackupScreen />
      </main>
    );
  if (s.screen === "report")
    return (
      <main className="main screen-main" aria-label="Report">
        <ReportScreen />
      </main>
    );
  if (s.screen === "flights")
    return (
      <main className="main screen-main" aria-label="Flight matching">
        <FlightMatchingScreen />
      </main>
    );
  if (s.screen === "settings")
    return (
      <main className="main screen-main" aria-label="Settings">
        <SettingsScreen />
      </main>
    );
  if (s.screen === "help")
    return (
      <main className="main screen-main" aria-label="Help">
        <HelpScreen />
      </main>
    );
  if (s.screen === "about")
    return (
      <main className="main screen-main" aria-label="About">
        <AboutScreen />
      </main>
    );
  return (
    <main className="main" aria-label="Items">
      {s.mode !== "calendar" && <Heading />}
      {s.mode === "calendar" ? (
        <CalendarView />
      ) : s.mode === "grid" ? (
        <GridView onOpen={open} />
      ) : (
        <DetailsView onOpen={open} />
      )}
    </main>
  );
}

function Shell() {
  const { s, dispatch, view } = useUi();
  // F6 cycles sidebar → main → inspector; Ctrl+I toggles the inspector.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "F6") {
        const regions = [
          ".sidebar",
          ".main [tabindex='0'], .main button",
          ".inspector button, .inspector input",
        ];
        const i = regions.findIndex((r) => document.activeElement?.closest(r.split(" ")[0]));
        const next = document.querySelector<HTMLElement>(regions[(i + 1) % regions.length]);
        next?.focus();
        e.preventDefault();
      } else if ((e.ctrlKey || e.metaKey) && !e.altKey) {
        // Window-wide shortcuts: work from the sidebar, calendar or grid.
        const k = e.key.toLowerCase();
        const modes = { "1": "calendar", "2": "grid", "3": "details" } as const;
        if (k === "i") dispatch({ t: "inspector", open: !s.inspector });
        else if (k === ",") dispatch({ t: "screen", screen: "settings" });
        else if (
          k === "t" &&
          s.screen === "library" &&
          (s.sel.focus !== null || s.sel.ranges.length)
        )
          dispatch({ t: "dialog", dialog: "timeShift" });
        else if (k === "o" && view && s.sel.focus !== null && !s.viewer)
          api
            .viewRows(view.view, s.sel.focus, 1)
            .then(([r]) => r && api.openExternal(r.id, "primary"))
            .catch(console.error);
        else if (k === "f") document.getElementById("search")?.focus();
        else if (k === "d" && !s.viewer && dayJumpWay(s) === "back") dispatch({ t: "backFromDay" });
        else if (k === "d" && !s.viewer && dayJumpWay(s) === "to") {
          // Show its day (ADR-062): the focused photo's.
          if (view && s.sel.focus !== null)
            api
              .viewRows(view.view, s.sel.focus, 1)
              .then(([r]) => r && dispatch({ t: "toDay", photo: r.id, captured: r.captured }))
              .catch(console.error);
        } else if (k in modes) dispatch({ t: "mode", mode: modes[k as keyof typeof modes] });
        else return;
        e.preventDefault();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [dispatch, s, view]);
  return (
    <div className={`shell${s.inspector && s.screen === "library" ? "" : " no-inspector"}`}>
      <Toolbar />
      <Sidebar />
      <Main />
      {s.inspector && s.screen === "library" && <Inspector />}
      <StatusBar />
      <KnownFacesBanner />
      <LibraryBackupBanner />
      <CrashBanner />
      {s.viewer && <Viewer />}
      {s.dialog === "timeShift" && <TimeShiftDialog />}
      <AiJobWindow />
      <NameFindWindow />
      <EditAdviceWindow />
      <FaceVideoWindow />
      <AircraftReviewWindow />
      {s.cloudHint && <CloudHintDialog />}
      <RouteWindow />
      <RouteFillWindow />
      <FlickrWindow />
    </div>
  );
}

/** Shown until the library is open: a catalog upgrade can take a minute. */
function Opening() {
  const [slow, setSlow] = useState(false);
  useEffect(() => {
    const t = window.setTimeout(() => setSlow(true), 3000);
    return () => window.clearTimeout(t);
  }, []);
  return (
    <div className="opening" role="status" data-testid="opening">
      <p>Opening your library…</p>
      {slow && (
        <p className="muted" data-testid="opening-slow">
          The first start after an update can take a minute while the catalog is upgraded.
        </p>
      )}
    </div>
  );
}

export default function App() {
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    api
      .appInfo()
      .then(setInfo)
      .catch((e) => setError(String(e)));
  }, []);
  if (error) return <p className="error">Keepsake could not start: {error}</p>;
  if (!info) return <Opening />;
  if (!info.library) return <FirstRun onReady={setInfo} uiTest={info.uiTest} />;
  return (
    <UiProvider key={info.library}>
      <Shell />
    </UiProvider>
  );
}
