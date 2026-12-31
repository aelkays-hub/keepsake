// The only way the UI talks to Keepsake: typed Tauri commands and events.
// Types come from src/bindings (generated from Rust by ts-rs).

import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

import type { FlightReportDto } from "./bindings/FlightReportDto";
import type { PlaceReportDto } from "./bindings/PlaceReportDto";
import type { RouteFillDto } from "./bindings/RouteFillDto";
import type { FlickrAskDto } from "./bindings/FlickrAskDto";
import type { FlickrFitDto } from "./bindings/FlickrFitDto";
import type { FlickrGroupsDto } from "./bindings/FlickrGroupsDto";
import type { SpotNameDto } from "./bindings/SpotNameDto";
import type { FlickrMapDto } from "./bindings/FlickrMapDto";
import type { FlickrPrepareDto } from "./bindings/FlickrPrepareDto";
import type { FlickrProgressDto } from "./bindings/FlickrProgressDto";
import type { FlickrRequestDto } from "./bindings/FlickrRequestDto";
import type { FlickrStatusDto } from "./bindings/FlickrStatusDto";
import type { FlickrAccountDto } from "./bindings/FlickrAccountDto";
import type { FlickrAccountPhotoDto } from "./bindings/FlickrAccountPhotoDto";
import type { AiInstallProgress } from "./bindings/AiInstallProgress";
import type { AircraftStatus } from "./bindings/AircraftStatus";
import type { AiFolderStatus } from "./bindings/AiFolderStatus";
import type { AiRangeStatus } from "./bindings/AiRangeStatus";
import type { AiStatus } from "./bindings/AiStatus";
import type { AiTagDto } from "./bindings/AiTagDto";
import type { AiTagsDto } from "./bindings/AiTagsDto";
import type { FaceDto } from "./bindings/FaceDto";
import type { FaceGroupsDto } from "./bindings/FaceGroupsDto";
import type { FaceReportDto } from "./bindings/FaceReportDto";
import type { PrintAnswerDto } from "./bindings/PrintAnswerDto";
import type { UndatedDto } from "./bindings/UndatedDto";
import type { UndatedLookDto } from "./bindings/UndatedLookDto";
import type { PrintsDto } from "./bindings/PrintsDto";
import type { FaceSplitDto } from "./bindings/FaceSplitDto";
import type { KnownFacesDto } from "./bindings/KnownFacesDto";
import type { NameChangeDto } from "./bindings/NameChangeDto";
import type { NameDto } from "./bindings/NameDto";
import type { NameFacesDto } from "./bindings/NameFacesDto";
import type { GeotagDecisionDto } from "./bindings/GeotagDecisionDto";
import type { GeotagDto } from "./bindings/GeotagDto";
import type { GeotagRenameDto } from "./bindings/GeotagRenameDto";
import type { GeotagStatusDto } from "./bindings/GeotagStatusDto";
import type { NamesStatusDto } from "./bindings/NamesStatusDto";
import type { FacesStatus } from "./bindings/FacesStatus";
import type { PersonDto } from "./bindings/PersonDto";
import type { PhotoFacesDto } from "./bindings/PhotoFacesDto";
import type { SuggestDto } from "./bindings/SuggestDto";
import type { AiAdviceDto } from "./bindings/AiAdviceDto";
import type { AircraftConfidenceDto } from "./bindings/AircraftConfidenceDto";
import type { AircraftBuiltDto } from "./bindings/AircraftBuiltDto";
import type { RouteReviewDto } from "./bindings/RouteReviewDto";
import type { Fr24AircraftDto } from "./bindings/Fr24AircraftDto";
import type { RegisterEntryDto } from "./bindings/RegisterEntryDto";
import type { RegisterProgress } from "./bindings/RegisterProgress";
import type { RegisterStatusDto } from "./bindings/RegisterStatusDto";
import type { FinDto } from "./bindings/FinDto";
import type { FinImportDto } from "./bindings/FinImportDto";
import type { Fr24AircraftStatusDto } from "./bindings/Fr24AircraftStatusDto";
import type { RouteStatusDto } from "./bindings/RouteStatusDto";
import type { RouteSuggestionDto } from "./bindings/RouteSuggestionDto";
import type { AircraftLookupDto } from "./bindings/AircraftLookupDto";
import type { AircraftNeighbourDto } from "./bindings/AircraftNeighbourDto";
import type { SamePlaneDto } from "./bindings/SamePlaneDto";
import type { AircraftReviewDto } from "./bindings/AircraftReviewDto";
import type { AircraftReviewItemDto } from "./bindings/AircraftReviewItemDto";
import type { ScoredMarkDto } from "./bindings/ScoredMarkDto";
import type { AskingDto } from "./bindings/AskingDto";
import type { CameraRawDto } from "./bindings/CameraRawDto";
import type { CameraRawPicksDto } from "./bindings/CameraRawPicksDto";
import type { EditAdviceDto } from "./bindings/EditAdviceDto";
import type { EditPhotoDto } from "./bindings/EditPhotoDto";
import type { EditSuggestionDto } from "./bindings/EditSuggestionDto";
import type { MeasuredDto } from "./bindings/MeasuredDto";
import type { FlightExportStatusDto } from "./bindings/FlightExportStatusDto";
import type { FaceVideoDaysDto } from "./bindings/FaceVideoDaysDto";
import type { AircraftOfDto } from "./bindings/AircraftOfDto";
import type { AircraftVideoDto } from "./bindings/AircraftVideoDto";
import type { AircraftVideoItemDto } from "./bindings/AircraftVideoItemDto";
import type { AircraftVideoPhotoDto } from "./bindings/AircraftVideoPhotoDto";
import type { AircraftVideoPicksDto } from "./bindings/AircraftVideoPicksDto";
import type { AircraftVideoStatusDto } from "./bindings/AircraftVideoStatusDto";
import type { BurstDto } from "./bindings/BurstDto";
import type { BurstPhotoDto } from "./bindings/BurstPhotoDto";
import type { BurstPickDto } from "./bindings/BurstPickDto";
import type { BurstSoundDto } from "./bindings/BurstSoundDto";
import type { BurstVideoStatusDto } from "./bindings/BurstVideoStatusDto";
import type { FaceVideoPicksDto } from "./bindings/FaceVideoPicksDto";
import type { FaceVideoStatusDto } from "./bindings/FaceVideoStatusDto";
import type { FlightBlanksDto } from "./bindings/FlightBlanksDto";
import type { FlightBlanksPreviewDto } from "./bindings/FlightBlanksPreviewDto";
import type { FlightBlanksStatusDto } from "./bindings/FlightBlanksStatusDto";
import type { FlightImportPreviewDto } from "./bindings/FlightImportPreviewDto";
import type { FlightImportResultDto } from "./bindings/FlightImportResultDto";
import type { FlightKeywordsDto } from "./bindings/FlightKeywordsDto";
import type { FlightMatchCountsDto } from "./bindings/FlightMatchCountsDto";
import type { FlightMatchDto } from "./bindings/FlightMatchDto";
import type { FlightReplacementDto } from "./bindings/FlightReplacementDto";
import type { AppInfo } from "./bindings/AppInfo";
import type { AssetMembers } from "./bindings/AssetMembers";
import type { BackupOverview } from "./bindings/BackupOverview";
import type { Bucket } from "./bindings/Bucket";
import type { CalendarLevelDto } from "./bindings/CalendarLevelDto";
import type { CardNotice } from "./bindings/CardNotice";
import type { CardScan } from "./bindings/CardScan";
import type { CloudInfo } from "./bindings/CloudInfo";
import type { CloudModelDto } from "./bindings/CloudModelDto";
import type { CloudProviderDto } from "./bindings/CloudProviderDto";
import type { CloudStarted } from "./bindings/CloudStarted";
import type { CloudStatusDto } from "./bindings/CloudStatusDto";
import type { CrashNotice } from "./bindings/CrashNotice";
import type { Details } from "./bindings/Details";
import type { DuplicateGroupDto } from "./bindings/DuplicateGroupDto";
import type { DuplicateMemberDto } from "./bindings/DuplicateMemberDto";
import type { DuplicateSummaryDto } from "./bindings/DuplicateSummaryDto";
import type { EditProgress } from "./bindings/EditProgress";
import type { EditResult } from "./bindings/EditResult";
import type { Facets } from "./bindings/Facets";
import type { FileMetadata } from "./bindings/FileMetadata";
import type { FolderDone } from "./bindings/FolderDone";
import type { FolderSaved } from "./bindings/FolderSaved";
import type { FolderNode } from "./bindings/FolderNode";
import type { ImportCheck } from "./bindings/ImportCheck";
import type { ImportPrefs } from "./bindings/ImportPrefs";
import type { ImportProgress } from "./bindings/ImportProgress";
import type { ImportRequest } from "./bindings/ImportRequest";
import type { ImportResult } from "./bindings/ImportResult";
import type { AircraftReport } from "./bindings/AircraftReport";
import type { AskAnswer } from "./bindings/AskAnswer";
import type { NameTreeNode } from "./bindings/NameTreeNode";
import type { SubjectGroupDto } from "./bindings/SubjectGroupDto";
import type { LibraryReport } from "./bindings/LibraryReport";
import type { LibraryBackupInfo } from "./bindings/LibraryBackupInfo";
import type { LibraryBackupItem } from "./bindings/LibraryBackupItem";
import type { LibraryBackupPrefs } from "./bindings/LibraryBackupPrefs";
import type { MaintDone } from "./bindings/MaintDone";
import type { MaintProgress } from "./bindings/MaintProgress";
import type { MemberDto } from "./bindings/MemberDto";
import type { OpenApp } from "./bindings/OpenApp";
import type { OpenChoice } from "./bindings/OpenChoice";
import type { OriginalPlace } from "./bindings/OriginalPlace";
import type { Preset } from "./bindings/Preset";
import type { Query } from "./bindings/Query";
import type { RenderSummary } from "./bindings/RenderSummary";
import type { ReportDrive } from "./bindings/ReportDrive";
import type { ReportGroup } from "./bindings/ReportGroup";
import type { Row } from "./bindings/Row";
import type { Selection } from "./bindings/Selection";
import type { SelectionSummary } from "./bindings/SelectionSummary";
import type { SettingsInfo } from "./bindings/SettingsInfo";
import type { SettingsSaved } from "./bindings/SettingsSaved";
import type { SettingsUpdate } from "./bindings/SettingsUpdate";
import type { Sidebar } from "./bindings/Sidebar";
import type { SortSpec } from "./bindings/SortSpec";
import type { ThumbsReady } from "./bindings/ThumbsReady";
import type { TimeShiftPreview } from "./bindings/TimeShiftPreview";
import type { VideoInfo } from "./bindings/VideoInfo";
import type { ViewInfo } from "./bindings/ViewInfo";
import type { ViewRecount } from "./bindings/ViewRecount";

export type {
  AiInstallProgress,
  AiFolderStatus,
  AiRangeStatus,
  AiStatus,
  AiTagDto,
  AiTagsDto,
  AppInfo,
  AircraftStatus,
  FaceDto,
  FacesStatus,
  FaceVideoDaysDto,
  AircraftOfDto,
  AircraftVideoDto,
  AircraftVideoItemDto,
  AircraftVideoPhotoDto,
  AircraftVideoPicksDto,
  AircraftVideoStatusDto,
  BurstDto,
  BurstPhotoDto,
  BurstPickDto,
  BurstSoundDto,
  BurstVideoStatusDto,
  FaceVideoPicksDto,
  FaceVideoStatusDto,
  PersonDto,
  PhotoFacesDto,
  SuggestDto,
  AiAdviceDto,
  AircraftConfidenceDto,
  AircraftBuiltDto,
  AircraftLookupDto,
  AircraftNeighbourDto,
  SamePlaneDto,
  AircraftReviewDto,
  AircraftReviewItemDto,
  ScoredMarkDto,
  AskingDto,
  EditAdviceDto,
  EditSuggestionDto,
  CameraRawDto,
  CameraRawPicksDto,
  EditPhotoDto,
  MeasuredDto,
  AssetMembers,
  BackupOverview,
  Bucket,
  CalendarLevelDto,
  CardNotice,
  CardScan,
  CrashNotice,
  Details,
  DuplicateGroupDto,
  DuplicateMemberDto,
  DuplicateSummaryDto,
  EditProgress,
  Facets,
  FileMetadata,
  FolderDone,
  FolderSaved,
  FolderNode,
  ImportCheck,
  ImportPrefs,
  ImportProgress,
  ImportRequest,
  ImportResult,
  LibraryReport,
  AircraftReport,
  LibraryBackupInfo,
  LibraryBackupItem,
  LibraryBackupPrefs,
  MaintDone,
  MaintProgress,
  MemberDto,
  OpenApp,
  OpenChoice,
  OriginalPlace,
  Preset,
  Query,
  RenderSummary,
  ReportDrive,
  ReportGroup,
  Row,
  Selection,
  SelectionSummary,
  CloudInfo,
  CloudModelDto,
  CloudProviderDto,
  CloudStarted,
  CloudStatusDto,
  SettingsInfo,
  SettingsSaved,
  SettingsUpdate,
  Sidebar,
  SortSpec,
  TimeShiftPreview,
  VideoInfo,
  ViewInfo,
  ViewRecount,
};

/** The two separate AI tasks for a date range. */
/** `aircraft`: Read aircraft (ADR-041) for the photos tagged Airplane,
 * Helicopter or Airport in a folder or on dates. */
export type AiTask = "duplicates" | "tags" | "aircraft" | "aircraft-again";

export const emptyQuery: Query = {
  text: null,
  from: null,
  to: null,
  camera: null,
  lens: null,
  kind: null,
  minRating: null,
  label: null,
  event: null,
  volume: null,
  session: null,
  undated: false,
};

/** A file path from the app as an URL the webview can load. */
export function fileUrl(path: string | null | undefined): string | null {
  if (!path) return null;
  // The mock backend (browser tests) hands out data URLs.
  if (path.startsWith("data:") || path.startsWith("http")) return path;
  return convertFileSrc(path);
}

/** How big a video Keepsake makes is. */
export type VideoSize = "hd" | "4k";

export const api = {
  appInfo: () => invoke<AppInfo>("app_info"),
  thirdPartyNotices: () => invoke<string>("third_party_notices"),
  aboutOpen: (url: string) => invoke<void>("about_open", { url }),
  libraryCreate: (path: string) => invoke<AppInfo>("library_create", { path }),
  libraryOpen: (path: string) => invoke<AppInfo>("library_open", { path }),

  viewOpen: (query: Query, sort: SortSpec) => invoke<ViewInfo>("view_open", { query, sort }),
  viewRows: (view: number, offset: number, limit: number) =>
    invoke<Row[]>("view_rows", { view, offset, limit }),
  viewIndexOf: (view: number, id: string) => invoke<number | null>("view_index_of", { view, id }),
  /** After an edit (ADR-065): the count now and the places that left. */
  viewRecount: (view: number, query: Query, sort: SortSpec) =>
    invoke<ViewRecount>("view_recount", { view, query, sort }),
  calendar: (query: Query, level: CalendarLevelDto) =>
    invoke<Bucket[]>("calendar", { query, level }),
  folderTree: (volume: string, parent: string | null, query: Query) =>
    invoke<FolderNode[]>("folder_tree", { volume, parent, query }),
  facets: () => invoke<Facets>("facets"),
  sidebar: () => invoke<Sidebar>("sidebar"),
  details: (id: string) => invoke<Details>("details", { id }),

  editRating: (selection: Selection, rating: number) =>
    invoke<EditResult>("edit_rating", { selection, rating }),
  editLabel: (selection: Selection, label: string | null) =>
    invoke<EditResult>("edit_label", { selection, label }),
  editComment: (selection: Selection, comment: string | null) =>
    invoke<EditResult>("edit_comment", { selection, comment }),
  selectionSummary: (selection: Selection) =>
    invoke<SelectionSummary>("selection_summary", { selection }),
  editKeywords: (selection: Selection, add: string[], remove: string[]) =>
    invoke<EditResult>("edit_keywords", { selection, add, remove }),
  /** Remove these on-device AI tags from every selected item, for good. */
  rejectAiTags: (selection: Selection, tags: string[]) =>
    invoke<EditResult>("edit_reject_ai_tags", { selection, tags }),
  /** Each keyword replaces the items' others of its kind (`Aircraft|Airline|…`). */
  replaceKeywords: (selection: Selection, keywords: string[]) =>
    invoke<EditResult>("edit_replace_keywords", { selection, keywords }),
  keywords: () => invoke<string[]>("keywords"),

  renderStatus: () => invoke<RenderSummary>("render_status"),
  renderSetVisible: (ids: string[]) => invoke<number>("render_set_visible", { ids }),

  importScan: (mount: string) => invoke<CardScan>("import_scan", { mount }),
  cardThumb: (mount: string, files: string[]) =>
    invoke<string | null>("card_thumb", { mount, files }),
  presetsList: () => invoke<Preset[]>("presets_list"),
  presetSave: (preset: Preset) => invoke<void>("preset_save", { preset }),
  importCheck: (
    request: ImportRequest,
    sizes: number[],
    first: string | null,
    firstMs: number | null,
  ) => invoke<ImportCheck>("import_check", { request, sizes, first, firstMs }),
  importStart: (request: ImportRequest) => invoke<void>("import_start", { request }),
  importCancel: () => invoke<void>("import_cancel"),
  presetDelete: (name: string) => invoke<boolean>("preset_delete", { name }),

  fullImage: (id: string, member: MemberDto) => invoke<string>("full_image", { id, member }),
  assetMembers: (id: string) => invoke<AssetMembers>("asset_members", { id }),
  videoInfo: (id: string) => invoke<VideoInfo>("video_info", { id }),
  /** Open in another application: `app` from `openChoices` ("" = system default), or the default.
   * Returns the line to show ("Opened with Photoshop", or what to do when
   * the program was already open and may not show the photo). */
  openExternal: (id: string, member: MemberDto, app: string | null = null) =>
    invoke<string>("open_external", { id, member, app }),
  /** Every metadata tag of an item's file (ExifTool; read only). */
  metadataAll: (id: string, member: MemberDto) =>
    invoke<FileMetadata>("metadata_all", { id, member }),
  openChoices: (id: string, member: MemberDto) =>
    invoke<OpenChoice[]>("open_choices", { id, member }),
  /** Where an item's original is, for "Show in Explorer / Finder". */
  originalPlace: (id: string) => invoke<OriginalPlace>("original_place", { id }),
  /** Open the folder holding the original, with the file selected. */
  showInFolder: (id: string) => invoke<null>("show_in_folder", { id }),

  timeShiftPreview: (selection: Selection, reference: string, correct: string) =>
    invoke<TimeShiftPreview>("time_shift_preview", { selection, reference, correct }),
  timeShiftApply: (selection: Selection, offsetS: number) =>
    invoke<EditResult>("time_shift_apply", { selection, offsetS }),
  timeZoneApply: (selection: Selection, offsetMin: number) =>
    invoke<EditResult>("time_zone_apply", { selection, offsetMin }),

  backupOverview: () => invoke<BackupOverview>("backup_overview"),
  libraryReport: () => invoke<LibraryReport>("library_report"),
  libraryReportCsv: (path: string) => invoke<string>("library_report_csv", { path }),
  aircraftReport: () => invoke<AircraftReport>("aircraft_report"),
  /** Ask in plain English (ADR-064): the search a question means. */
  ask: (question: string) => invoke<AskAnswer>("ask", { question }),
  aircraftReportCsv: (path: string) => invoke<string>("aircraft_report_csv", { path }),
  /** The sidebar's tree by airline, type or registration (ADR-053). */
  /** The sidebar's tree by face: each person, then the unnamed faces. */
  facesTree: () => invoke<NameTreeNode[]>("faces_tree"),
  subjectsTree: () => invoke<SubjectGroupDto[]>("subjects_tree"),
  flightReport: () => invoke<FlightReportDto>("flight_report"),
  placeReport: () => invoke<PlaceReportDto>("place_report"),
  placeReportCsv: (path: string) => invoke<string>("place_report_csv", { path }),
  flightReportCsv: (path: string) => invoke<string>("flight_report_csv", { path }),
  backupRun: (dest: string, label: string | null) => invoke<void>("backup_run", { dest, label }),
  verifyRun: (volume: string) => invoke<void>("verify_run", { volume }),
  maintCancel: () => invoke<void>("maint_cancel"),
  folderAdd: (path: string) => invoke<void>("folder_add", { path }),
  editedFolders: () => invoke<string[]>("edited_folders"),
  editedFolderAdd: (path: string) => invoke<string[]>("edited_folder_add", { path }),
  editedFolderRemove: (path: string) => invoke<string[]>("edited_folder_remove", { path }),
  /** Scan again one folder of a volume (`path` on it; `null` the whole volume). */
  folderRescan: (volume: string, path: string | null) =>
    invoke<void>("folder_rescan", { volume, path }),

  /** Backups of the library alone (Backup → Database only). */
  libraryBackupInfo: () => invoke<LibraryBackupInfo>("library_backup_info"),
  libraryBackupSet: (prefs: LibraryBackupPrefs) =>
    invoke<LibraryBackupInfo>("library_backup_set", { prefs }),
  libraryBackupNow: () => invoke<void>("library_backup_now"),
  libraryBackupStop: () => invoke<void>("library_backup_stop"),
  libraryBackupRestore: (name: string) => invoke<void>("library_backup_restore", { name }),
  settingsGet: () => invoke<SettingsInfo>("settings_get"),
  settingsSet: (update: SettingsUpdate) => invoke<SettingsSaved>("settings_set", { update }),
  cacheRemoveOld: (path: string) => invoke<number>("cache_remove_old", { path }),

  diagnosticReport: () => invoke<string>("diagnostic_report"),
  openLogFolder: () => invoke<string>("open_log_folder"),
  logUiError: (message: string, detail: string | null) =>
    invoke<void>("log_ui_error", { message, detail }),
  crashNotice: () => invoke<CrashNotice | null>("crash_notice"),
  crashDismiss: () => invoke<void>("crash_dismiss"),
  uiReady: (what: string) => invoke<number>("ui_ready", { what }),

  aiStatus: () => invoke<AiStatus>("ai_status"),
  /** Turn AI on (downloads the model first if needed) or off. */
  aiEnable: (enabled: boolean, gpu: boolean | null = null) =>
    invoke<void>("ai_enable", { enabled, gpu }),
  aiInstallCancel: () => invoke<void>("ai_install_cancel"),
  aiRemoveModel: () => invoke<boolean>("ai_remove_model"),
  /** Read aircraft (ADR-041): on downloads the text models first. */
  aircraftStatus: () => invoke<AircraftStatus>("aircraft_status"),
  aircraftEnable: (enabled: boolean) => invoke<void>("aircraft_enable", { enabled }),
  aircraftInstallCancel: () => invoke<void>("aircraft_install_cancel"),
  aircraftRemoveModels: () => invoke<boolean>("aircraft_remove_models"),
  /** Read the aircraft in the picked photos, on this computer; then how
   * far it has got, and stopping it. */
  aircraftRead: (selection: Selection) => invoke<CloudStarted>("aircraft_read", { selection }),
  aircraftReadStatus: (ids: string[]) => invoke<CloudStatusDto>("aircraft_read_status", { ids }),
  aircraftReadStop: (ids: string[]) => invoke<void>("aircraft_read_stop", { ids }),
  /** Read aircraft with AI (ADR-060, ADR-061): one photo's full-size
   * picture to `providerId`, with the photographer's `hint` (blank: none);
   * `search`: search the web with the markings read when no registration
   * is read surely. What it reads waits in the review window. */
  aircraftCloudRead: (id: string, providerId: string, hint = "", search = false) =>
    invoke<CloudStarted>("aircraft_cloud_read", {
      id,
      providerId,
      hint: hint.trim() ? hint : null,
      search,
    }),
  /** The review window: the photos a folder (`volume`, `folder`) or dates
   * (`from`, `to`) are read for. */
  aircraftTargetIds: (t: { volume?: string; folder?: string; from?: string; to?: string }) =>
    invoke<string[]>("aircraft_target_ids", {
      volume: t.volume ?? null,
      folder: t.folder ?? null,
      from: t.from ?? null,
      to: t.to ?? null,
    }),
  /** Every photo whose aircraft read waits for review, the latest taken
   * first (the aircraft report's Waiting for review). */
  aircraftWaitingIds: () => invoke<string[]>("aircraft_waiting_ids"),
  /** What was read in `ids` so far, offered at `confidence` (the saved one
   * when `null`). Thumbnails and neighbours only for `shown` (all when
   * `null`). */
  aircraftReview: (
    ids: string[],
    confidence: AircraftConfidenceDto | null = null,
    shown: string[] | null = null,
  ) => invoke<AircraftReviewDto>("aircraft_review", { ids, confidence, shown }),
  aircraftSetConfidence: (confidence: AircraftConfidenceDto) =>
    invoke<AircraftConfidenceDto>("aircraft_set_confidence", { confidence }),
  /** Accept a photo's read: these keywords are added (none: dismissed),
   * to the photo and to the `neighbours` ticked (`null`: not shown, so the
   * alike ones). */
  /** Returns the neighbours accepted with it (they are not asked about again). */
  aircraftAccept: (id: string, keywords: string[], neighbours: string[] | null = []) =>
    invoke<string[]>("aircraft_accept", { id, keywords, neighbours }),
  /** The other photos of an accepted registration that lack its airline
   * or type. */
  aircraftSamePlane: (id: string, keywords: string[]) =>
    invoke<SamePlaneDto[]>("aircraft_same_plane", { id, keywords }),
  aircraftAddKeywords: (ids: string[], keywords: string[]) =>
    invoke<number>("aircraft_add_keywords", { ids, keywords }),
  /** Look registrations up online (adsbdb.com). */
  aircraftSetLookup: (enabled: boolean) => invoke<void>("aircraft_set_lookup", { enabled }),
  aircraftDismiss: (id: string) => invoke<void>("aircraft_dismiss", { id }),
  /** Find the flight of the registration offered for one photo read on its
   * own (ADR-073); `false`: not asked (Find the route online off, or the
   * photo is from before 2023). */
  aircraftReadFlight: (id: string, registration: string) =>
    invoke<boolean>("aircraft_read_flight", { id, registration }),
  /** When the aircraft of these registrations were built (ADR-044). */
  aircraftBuilt: (registrations: string[]) =>
    invoke<AircraftBuiltDto[]>("aircraft_built", { registrations }),
  /** Type when a registration's aircraft was built (null: forget it);
   * how many photos changed. */
  aircraftSetBuilt: (registration: string, built: string | null) =>
    invoke<number>("aircraft_set_built", { registration, built }),
  /** Download OpenSky's aircraft database (build years), once. */
  aircraftBuiltInstall: () => invoke<void>("aircraft_built_install"),
  aircraftBuiltCancel: () => invoke<void>("aircraft_built_cancel"),
  aircraftBuiltRemove: () => invoke<boolean>("aircraft_built_remove"),
  /** Add route (ADR-044): the setting, the OpenSky API client (kept in the
   * OS's credential store), and finding the photos' flights. */
  aircraftRouteStatus: () => invoke<RouteStatusDto>("aircraft_route_status"),
  aircraftSetRoute: (enabled: boolean) => invoke<void>("aircraft_set_route", { enabled }),
  aircraftSetRouteEastern: (eastern: boolean) =>
    invoke<void>("aircraft_set_route_eastern", { eastern }),
  aircraftRouteAgain: (ids: string[]) => invoke<number>("aircraft_route_again", { ids }),
  aircraftRouteSetCode: (registration: string, code: string | null) =>
    invoke<void>("aircraft_route_set_code", { registration, code }),
  openskySetCredentials: (clientId: string, secret: string) =>
    invoke<void>("opensky_set_credentials", { clientId, secret }),
  openskyTest: () => invoke<string>("opensky_test"),
  aircraftSetRouteSource: (source: string) => invoke<void>("aircraft_set_route_source", { source }),
  flightradarSetToken: (token: string) => invoke<void>("flightradar_set_token", { token }),
  flightradarTest: () => invoke<string>("flightradar_test"),
  fr24Aircraft: (registration: string) =>
    invoke<Fr24AircraftDto | null>("fr24_aircraft", { registration }),
  fr24SetAuto: (on: boolean) => invoke<void>("fr24_set_auto", { on }),
  aircraftRegisters: () => invoke<RegisterStatusDto[]>("aircraft_registers"),
  aircraftRegisterUpdate: (id: string) => invoke<void>("aircraft_register_update", { id }),
  aircraftRegisterCancel: (id: string) => invoke<void>("aircraft_register_cancel", { id }),
  aircraftRegisterRemove: (id: string) => invoke<void>("aircraft_register_remove", { id }),
  flightExportDefaultName: () => invoke<string>("flight_export_default_name"),
  flightExportStart: (path: string, aviationOnly: boolean) =>
    invoke<FlightExportStatusDto>("flight_export_start", { path, aviationOnly }),
  flightExportStatus: () => invoke<FlightExportStatusDto>("flight_export_status"),
  flightExportCancel: () => invoke<void>("flight_export_cancel"),
  /** Choose the best photos of these aircraft, in the background; `per`
   * null: as last time (ADR-090). */
  aircraftVideoChoose: (of: AircraftOfDto, per: string | null) =>
    invoke<AircraftVideoStatusDto>("aircraft_video_choose", { of, per }),
  aircraftVideoStatus: () => invoke<AircraftVideoStatusDto>("aircraft_video_status"),
  aircraftVideoCancel: () => invoke<void>("aircraft_video_cancel"),
  aircraftVideoShow: (of: AircraftOfDto) => invoke<AircraftVideoDto>("aircraft_video_show", { of }),
  aircraftVideoPhotos: (of: AircraftOfDto, key: string) =>
    invoke<AircraftVideoPhotoDto[]>("aircraft_video_photos", { of, key }),
  aircraftVideoSave: (of: AircraftOfDto, picks: AircraftVideoPicksDto) =>
    invoke<AircraftVideoDto>("aircraft_video_save", { of, picks }),
  aircraftVideoDefaultName: (of: AircraftOfDto) =>
    invoke<string>("aircraft_video_default_name", { of }),
  aircraftVideoMake: (of: AircraftOfDto, size: VideoSize, path: string) =>
    invoke<AircraftVideoStatusDto>("aircraft_video_make", { of, size, path }),
  burstList: () => invoke<BurstDto[]>("burst_list"),
  burstPhotos: (burst: string) => invoke<BurstPhotoDto[]>("burst_photos", { burst }),
  burstVideoMake: (
    bursts: BurstPickDto[],
    speed: number,
    steady: boolean,
    reverse: boolean,
    sound: BurstSoundDto | null,
    size: VideoSize,
    path: string,
  ) =>
    invoke<BurstVideoStatusDto>("burst_video_make", {
      bursts,
      speed,
      steady,
      reverse,
      sound,
      size,
      path,
    }),
  /** A few seconds of a sound as it is in a video: a WAV file. */
  burstSoundSample: (sound: BurstSoundDto) => invoke<ArrayBuffer>("burst_sound_sample", { sound }),
  burstVideoStatus: () => invoke<BurstVideoStatusDto>("burst_video_status"),
  burstVideoCancel: () => invoke<void>("burst_video_cancel"),
  faceVideoChoose: (person: number) => invoke<FaceVideoStatusDto>("face_video_choose", { person }),
  faceVideoStatus: () => invoke<FaceVideoStatusDto>("face_video_status"),
  faceVideoCancel: () => invoke<void>("face_video_cancel"),
  faceVideoDays: (person: number) => invoke<FaceVideoDaysDto>("face_video_days", { person }),
  faceVideoSave: (person: number, picks: FaceVideoPicksDto) =>
    invoke<FaceVideoDaysDto>("face_video_save", { person, picks }),
  faceVideoDefaultName: (person: number) => invoke<string>("face_video_default_name", { person }),
  faceVideoMake: (person: number, size: VideoSize, path: string) =>
    invoke<FaceVideoStatusDto>("face_video_make", { person, size, path }),
  /** Aircraft photos with a flight detail missing (ADR-099); `started`: only
   * those with a flight number, a From or a To. */
  flightBlanksScan: (started: boolean) =>
    invoke<FlightBlanksDto>("flight_blanks_scan", { started }),
  flightBlanksExport: (path: string, started: boolean) =>
    invoke<FlightBlanksDto>("flight_blanks_export", { path, started }),
  flightBlanksPreview: (path: string) =>
    invoke<FlightBlanksPreviewDto>("flight_blanks_preview", { path }),
  /** In the background: follow with `flightBlanksStatus`. */
  flightBlanksFill: (path: string, fileBlake3: string) =>
    invoke<FlightBlanksStatusDto>("flight_blanks_fill", { path, fileBlake3 }),
  flightBlanksStatus: () => invoke<FlightBlanksStatusDto>("flight_blanks_status"),
  flightBlanksStop: () => invoke<void>("flight_blanks_stop"),
  flightImportPreview: (path: string) =>
    invoke<FlightImportPreviewDto>("flight_import_preview", { path }),
  flightImportApply: (path: string, fileBlake3: string) =>
    invoke<FlightImportResultDto>("flight_import_apply", { path, fileBlake3 }),
  flightMatches: (statuses: string[], reviews: string[], conflictsOnly: boolean) =>
    invoke<FlightMatchDto[]>("flight_matches", { statuses, reviews, conflictsOnly }),
  flightMatchCounts: () => invoke<FlightMatchCountsDto>("flight_match_counts"),
  /** With `replace`, keywords the flight disagrees with are replaced by its own. */
  /** Accepts and adds the flight's keywords where the photo has none; with
   * `replace`, those it disagrees with are replaced. Returns what changed. */
  flightMatchAccept: (id: string, index: number | null, replace = false) =>
    invoke<FlightReplacementDto>("flight_match_accept", { id, index, replace }),
  flightMatchReplacement: (id: string, index: number | null, replace = true) =>
    invoke<FlightReplacementDto>("flight_match_replacement", { id, index, replace }),
  flightMatchReject: (id: string) => invoke<FlightMatchDto>("flight_match_reject", { id }),
  /** A group (the same flight on the same day): each photo decided as
   * one, with its own keywords; returns the keywords removed and added
   * across them, each once. */
  flightMatchAcceptMany: (ids: string[], index: number | null, replace = false) =>
    invoke<FlightReplacementDto>("flight_match_accept_many", { ids, index, replace }),
  flightMatchReplacementMany: (ids: string[], index: number | null, replace = true) =>
    invoke<FlightReplacementDto>("flight_match_replacement_many", { ids, index, replace }),
  /** Accept for every photo of `ids` with the keywords settled on in the
   * Accept box: `remove` taken out, `add` put in where missing. */
  flightMatchAcceptWith: (ids: string[], index: number | null, add: string[], remove: string[]) =>
    invoke<FlightReplacementDto>("flight_match_accept_with", { ids, index, add, remove }),
  /** An airport typed in the Accept box: its keyword (IATA code where
   * known) and its country's, `Aircraft|To|DXB` form. */
  flightAirportKeywords: (code: string, to: boolean) =>
    invoke<string[]>("flight_airport_keywords", { code, to }),
  /** What the Accept box proposes for the chosen flight across `ids`:
   * every keyword of it they lack, and those it disagrees with. */
  flightMatchProposal: (ids: string[], index: number | null) =>
    invoke<FlightReplacementDto>("flight_match_proposal", { ids, index }),
  /** Each photo's thumbnail file (when made) and when it was taken to the
   * millisecond, its local time (the review's grid). */
  flightThumbs: (ids: string[]) =>
    invoke<[string | null, string | null][]>("flight_thumbs", { ids }),
  flightMatchRejectMany: (ids: string[]) => invoke<null>("flight_match_reject_many", { ids }),
  flightMatchReopenMany: (ids: string[]) => invoke<null>("flight_match_reopen_many", { ids }),
  flightMatchReopen: (id: string) => invoke<FlightMatchDto>("flight_match_reopen", { id }),
  flightMatchAddRouteKeywords: (ids: string[] | null) =>
    invoke<FlightKeywordsDto>("flight_match_add_route_keywords", { ids }),
  flightMatchAddRegistration: (id: string) =>
    invoke<string>("flight_match_add_registration", { id }),
  aircraftFins: () => invoke<FinDto[]>("aircraft_fins"),
  aircraftFinsImport: (path: string) => invoke<FinImportDto>("aircraft_fins_import", { path }),
  aircraftFinsCsv: (path: string) => invoke<string>("aircraft_fins_csv", { path }),
  aircraftFinsLearn: () => invoke<number>("aircraft_fins_learn"),
  aircraftFinForget: (f: { airline: string; fin: string; registration: string; source: string }) =>
    invoke<void>("aircraft_fin_forget", f),
  aircraftRegister: (registration: string) =>
    invoke<RegisterEntryDto | null>("aircraft_register", { registration }),
  fr24AircraftStatus: () => invoke<Fr24AircraftStatusDto>("fr24_aircraft_status"),
  fr24AircraftStart: () => invoke<boolean>("fr24_aircraft_start"),
  fr24AircraftStop: () => invoke<void>("fr24_aircraft_stop"),
  aircraftRoute: (selection: Selection) => invoke<CloudStarted>("aircraft_route", { selection }),
  /** Fill in route keywords (in the background): the photos asked about. */
  aircraftRouteFill: (selection: Selection) =>
    invoke<RouteFillDto>("aircraft_route_fill", { selection }),
  /** Tag a photo with the flight number chosen; returns the keyword. */
  aircraftRouteFillChoose: (id: string, flight: string) =>
    invoke<string>("aircraft_route_fill_choose", { id, flight }),
  aircraftRouteFillStatus: (ids: string[]) =>
    invoke<RouteFillDto>("aircraft_route_fill_status", { ids }),
  /** Upload to Flickr (ADR-046): the account, never its key or tokens. */
  flickrStatus: () => invoke<FlickrStatusDto>("flickr_status"),
  /** Save the Flickr API key and secret (both blank: remove them). */
  flickrSetApp: (key: string, secret: string) =>
    invoke<FlickrStatusDto>("flickr_set_app", { key, secret }),
  /** Start signing in: opens Flickr's page; returns its address. */
  flickrSignInStart: () => invoke<string>("flickr_sign_in_start"),
  /** Finish signing in with the code Flickr showed. */
  flickrSignInFinish: (code: string) => invoke<FlickrStatusDto>("flickr_sign_in_finish", { code }),
  flickrSignOut: () => invoke<FlickrStatusDto>("flickr_sign_out"),
  flickrTest: () => invoke<string>("flickr_test"),
  /** Open a photo's Flickr page in the browser. */
  flickrOpen: (url: string) => invoke<void>("flickr_open", { url }),
  flickrPrepare: (
    selection: Selection,
    opts: {
      camera: boolean;
      machine: boolean;
      parents: boolean;
      place: boolean;
      placeText: boolean;
    },
  ) => invoke<FlickrPrepareDto>("flickr_prepare", { selection, ...opts }),
  /** Upload these photos in the background; returns how many were queued. */
  flickrUpload: (items: FlickrRequestDto[], privacy: string, onMap: boolean) =>
    invoke<number>("flickr_upload", { items, privacy, onMap }),
  flickrUploadStatus: (ids: string[]) => invoke<FlickrProgressDto>("flickr_upload_status", { ids }),
  flickrUploadStop: (ids: string[]) => invoke<void>("flickr_upload_stop", { ids }),
  /** Report → Flickr: read the account from Flickr in the background
   * (`again`: even when read already this session). */
  flickrAccountRead: (again: boolean) => invoke<FlickrAccountDto>("flickr_account_read", { again }),
  /** Where reading the account stands; the tree by upload date once read. */
  flickrAccount: () => invoke<FlickrAccountDto>("flickr_account"),
  /** Report → Flickr (ADR-110): the photos uploaded and Flickr's map. */
  flickrMap: () => invoke<FlickrMapDto>("flickr_map"),
  /** Put those that can be on it, in the background. */
  flickrMapAdd: () => invoke<number>("flickr_map_add"),
  flickrMapStop: () => invoke<void>("flickr_map_stop"),
  /** Flickr's page to choose who sees locations. */
  flickrMapSetting: () => invoke<void>("flickr_map_setting"),
  /** Report → Flickr → Groups (ADR-105): the groups as last read. */
  flickrGroups: () => invoke<FlickrGroupsDto>("flickr_groups"),
  /** Read them from Flickr in the background (`again`: all of them). */
  flickrGroupsRead: (again: boolean) => invoke<void>("flickr_groups_read", { again }),
  flickrGroupsStop: () => invoke<void>("flickr_groups_stop"),
  flickrGroupsCsv: (path: string) => invoke<string>("flickr_groups_csv", { path }),
  /** The groups each of these photos fits, best first. */
  flickrGroupsFor: (photos: FlickrAskDto[]) =>
    invoke<FlickrFitDto[][]>("flickr_groups_for", { photos }),
  /** The photos uploaded to Flickr on a day (`2024-06-15`). */
  flickrAccountDay: (date: string) =>
    invoke<FlickrAccountPhotoDto[]>("flickr_account_day", { date }),
  aircraftRouteStop: (ids: string[]) => invoke<void>("aircraft_route_stop", { ids }),
  aircraftRouteReview: (ids: string[]) => invoke<RouteReviewDto>("aircraft_route_review", { ids }),
  aircraftRouteAccept: (id: string, keywords: string[]) =>
    invoke<number>("aircraft_route_accept", { id, keywords }),
  /** The routes other photos tagged with `flight` show (most photos, then
   * most recent first): offered when a route is typed by hand. */
  aircraftRouteSuggest: (id: string, flight: string) =>
    invoke<RouteSuggestionDto[]>("aircraft_route_suggest", { id, flight }),
  /** Recognise faces (ADR-040): on downloads the face models first. */
  facesStatus: () => invoke<FacesStatus>("faces_status"),
  facesEnable: (enabled: boolean) => invoke<void>("faces_enable", { enabled }),
  facesInstallCancel: () => invoke<void>("faces_install_cancel"),
  /** Search every photo not searched yet; returns how many were queued. */
  facesScanAll: () => invoke<number>("faces_scan_all"),
  facesStop: () => invoke<number>("faces_stop"),
  /** Forget every face, person and decision; returns how many faces. */
  facesDeleteAll: () => invoke<number>("faces_delete_all"),
  facesRemoveModels: () => invoke<boolean>("faces_remove_models"),
  /** Edit suggestions (ADR-042): kept, or measured now (`again`: measured
   * again). `waiting`: the preview is being made first (ask again). */
  editSuggestions: (id: string, again = false) =>
    invoke<EditAdviceDto>("edit_suggestions", { id, again }),
  /** Ask an AI for this photo's edit suggestions (in the background). */
  editSuggestionsAsk: (id: string, providerId: string) =>
    invoke<EditAdviceDto>("edit_suggestions_ask", { id, providerId }),
  editSuggestionsStop: (id: string) => invoke<void>("edit_suggestions_stop", { id }),
  editSuggestionsCameraRaw: (id: string, picks: CameraRawDto[]) =>
    invoke<string>("edit_suggestions_camera_raw", { id, picks }),
  /** The photos of a selection for Edit suggestions (ADR-076): videos left
   * out; more than 10 photos is an error. */
  editSuggestionsPhotos: (selection: Selection) =>
    invoke<EditPhotoDto[]>("edit_suggestions_photos", { selection }),
  /** Send to Camera Raw for several photos at once (ADR-076). */
  editSuggestionsCameraRawMany: (items: CameraRawPicksDto[]) =>
    invoke<string>("edit_suggestions_camera_raw_many", { items }),
  /** Name and find (ADR-040). A photo not searched yet is searched now:
   * `searched` is false until it has been (ask again). */
  facesOfPhoto: (id: string, search = true) =>
    invoke<PhotoFacesDto>("faces_of_photo", { id, search }),
  facesPeople: () => invoke<PersonDto[]>("faces_people"),
  facesName: (face: number, name: string) => invoke<PersonDto>("faces_name", { face, name }),
  /** The photos are this person's and nobody else's (a drop on the face tree). */
  facesTagPerson: (selection: Selection, name: string) =>
    invoke<EditResult>("faces_tag_person", { selection, name }),
  /** Search every photo not searched yet; returns how many were queued. */
  facesFind: () => invoke<number>("faces_find"),
  /** `matchPct`: a new cut-off (stricter or looser), kept for next time. */
  facesSuggest: (person: number, matchPct: number | null = null) =>
    invoke<SuggestDto>("faces_suggest", { person, matchPct }),
  /** A person's confirmed faces, least like the others first. */
  facesCheck: (person: number) => invoke<FaceDto[]>("faces_check", { person }),
  facesReview: (person: number) => invoke<FaceDto[]>("faces_review", { person }),
  /** Returns [confirmed, rejected]. */
  facesDecide: (person: number, confirm: number[], reject: number[]) =>
    invoke<[number, number]>("faces_decide", { person, confirm, reject }),
  /** The viewer's face menu: not this person, or not a face (hidden). */
  facesNotPerson: (face: number) => invoke<boolean>("faces_not_person", { face }),
  /** The photo's primary face (ADR-078): `face`, null for nobody, or
   * worked out again (`automatic`). */
  facesSetPrimary: (photo: string, face: number | null, automatic = false) =>
    invoke<void>("faces_set_primary", { photo, face, automatic }),
  facesNotFace: (face: number) => invoke<void>("faces_not_face", { face }),
  /** Tools → Report → Faces (ADR-068): who is named, in how many photos,
   * and the faces with no name. */
  facesReport: () => invoke<FaceReportDto>("faces_report"),
  /** The unnamed faces in look-alike groups. */
  facesUnnamedGroups: () => invoke<FaceGroupsDto>("faces_unnamed_groups"),
  /** Name several faces at once (one a photo); their sidecars follow. */
  facesNameMany: (faces: number[], name: string) =>
    invoke<NameFacesDto>("faces_name_many", { faces, name }),
  /** One name's faces sorted into the people they look like (ADR-100). */
  facesSplit: (name: string, alikePct: number | null = null) =>
    invoke<FaceSplitDto>("faces_split", { name, alikePct }),
  /** "Not a face" on several faces; returns how many were hidden. */
  /** Tools → Place locations (ADR-103). Only geotagAsk goes online. */
  geotagList: () => invoke<GeotagDto>("geotag_list"),
  geotagService: (enabled: boolean, service: string) =>
    invoke<void>("geotag_service", { enabled, service }),
  geotagDecide: (decisions: GeotagDecisionDto[]) => invoke<void>("geotag_decide", { decisions }),
  /** `called`: what a private place is called on Flickr; null: as it is. */
  geotagDescribe: (
    key: string,
    address: string | null,
    isPrivate: boolean,
    called: string | null,
  ) => invoke<void>("geotag_describe", { key, address, private: isPrivate, called }),
  /** This address is right, though the place search does not know it (ADR-107). */
  geotagConfirm: (key: string, address: string, at: { lat: number; lon: number } | null) =>
    invoke<void>("geotag_confirm", { key, address, lat: at?.lat ?? null, lon: at?.lon ?? null }),
  geotagRename: (rename: GeotagRenameDto) => invoke<void>("geotag_rename", { rename }),
  /** Make these the spots within a place, on its photos too (ADR-106). */
  geotagSpots: (key: string, spots: SpotNameDto[]) => invoke<void>("geotag_spots", { key, spots }),
  /** The spots listed within a place, and one more. */
  placeSpots: (country: string | null, city: string | null, name: string) =>
    invoke<string[]>("place_spots", { country, city, name }),
  placeSpotAdd: (country: string | null, city: string | null, name: string, spot: string) =>
    invoke<void>("place_spot_add", { country, city, name, spot }),
  geotagAsk: (keys: string[]) => invoke<void>("geotag_ask", { keys }),
  geotagSave: () => invoke<void>("geotag_save"),
  geotagStatus: () => invoke<GeotagStatusDto>("geotag_status"),
  geotagStop: () => invoke<void>("geotag_stop"),
  /** Show a spot on OpenStreetMap; with none, its copyright page. */
  geotagOpen: (lat: number | null = null, lon: number | null = null) =>
    invoke<void>("geotag_open", { lat, lon }),
  namesList: () => invoke<NameDto[]>("names_list"),
  namesTogether: (a: string, b: string) => invoke<number>("names_together", { a, b }),
  namesStatus: () => invoke<NamesStatusDto>("names_status"),
  namesRename: (changes: NameChangeDto[]) => invoke<void>("names_rename", { changes }),
  namesFinish: () => invoke<void>("names_finish"),
  facesKnown: () => invoke<KnownFacesDto>("faces_known"),
  facesKnownCount: () => invoke<number>("faces_known_count"),
  facesKnownAnswer: (person: number, confirm: number[], reject: number[]) =>
    invoke<number>("faces_known_answer", { person, confirm, reject }),
  facesNotFaces: (faces: number[]) => invoke<number>("faces_not_faces", { faces }),
  /** "Don't know them" (ADR-079): off the faces with no name; how many. */
  facesDontKnow: (faces: number[]) => invoke<number>("faces_dont_know", { faces }),
  /** Such a face back with the faces with no name. */
  facesPutBack: (face: number) => invoke<boolean>("faces_put_back", { face }),
  /** Report → Pictures of pictures (ADR-080). */
  printsReport: () => invoke<PrintsDto>("prints_report"),
  printsOfPhoto: (id: string) => invoke<PrintAnswerDto>("prints_of_photo", { id }),
  /** They are pictures of pictures (true), are not (false), or not answered
   * (null). `taken`: the originals' date, "" for not known, null as it is. */
  printsAnswer: (ids: string[], print: boolean | null, taken: string | null = null) =>
    invoke<null>("prints_answer", { ids, print, taken }),
  /** Report → No date (ADR-081). */
  undatedReport: () => invoke<UndatedDto>("undated_report"),
  /** Look at how old the faces look, in the background. */
  undatedLook: () => invoke<UndatedLookDto>("undated_look"),
  undatedLookStatus: () => invoke<UndatedLookDto>("undated_look_status"),
  undatedLookStop: () => invoke<null>("undated_look_stop"),
  /** Put photos in an age band; null: as they look. */
  undatedMove: (ids: string[], band: string | null) => invoke<null>("undated_move", { ids, band }),
  /** When photos were really taken; "" for not known. */
  undatedDate: (ids: string[], taken: string) => invoke<null>("undated_date", { ids, taken }),
  /** Days with duplicates, from `from` to `to` (`YYYY-MM-DD`; null: no bound). */
  /** Photos taken within `seconds` of each other are compared. */
  aiDuplicates: (from: string | null, to: string | null, seconds: number) =>
    invoke<DuplicateSummaryDto>("ai_duplicates", { from, to, seconds }),
  /** Find duplicates (the RAW photos) or tag the photos of these dates:
   * queued ahead of other work. */
  aiAnalyzeRange: (from: string, to: string, what: AiTask) =>
    invoke<AiRangeStatus>("ai_analyze_range", { from, to, what }),
  aiRangeStatus: (from: string, to: string, what: AiTask) =>
    invoke<AiRangeStatus>("ai_range_status", { from, to, what }),
  /** Find duplicates or tag the photos of a folder and the folders in it
   * (`""`: the whole drive). */
  aiAnalyzeFolder: (volume: string, folder: string, what: AiTask) =>
    invoke<AiFolderStatus>("ai_analyze_folder", { volume, folder, what }),
  aiFolderStatus: (volume: string, folder: string, what: AiTask) =>
    invoke<AiFolderStatus>("ai_folder_status", { volume, folder, what }),
  /** The same for the photos with no date (the calendar's "No date"). */
  aiAnalyzeUndated: (what: AiTask) => invoke<AiFolderStatus>("ai_analyze_undated", { what }),
  aiUndatedStatus: (what: AiTask) => invoke<AiFolderStatus>("ai_undated_status", { what }),
  aiUndatedStop: (what: AiTask) => invoke<void>("ai_undated_stop", { what }),
  /** Tag with AI (ADR-036, ADR-038): each provider's key and model, the
   * provider offered first, and the photos sent to one. */
  aiCloudInfo: () => invoke<CloudInfo>("ai_cloud_info"),
  /** `null`: remove the key. */
  aiCloudSetKey: (providerId: string, key: string | null) =>
    invoke<CloudInfo>("ai_cloud_set_key", { providerId, key }),
  aiCloudSetModel: (model: string) => invoke<CloudInfo>("ai_cloud_set_model", { model }),
  aiCloudSetDefault: (providerId: string) =>
    invoke<CloudInfo>("ai_cloud_set_default", { providerId }),
  aiCloudTag: (selection: Selection, providerId: string) =>
    invoke<CloudStarted>("ai_cloud_tag", { selection, providerId }),
  aiCloudStatus: (ids: string[], providerId: string) =>
    invoke<CloudStatusDto>("ai_cloud_status", { ids, providerId }),
  aiCloudStop: (ids: string[], providerId: string) =>
    invoke<void>("ai_cloud_stop", { ids, providerId }),
  /** Stop a date range's work: queued jobs are dropped; what was done stays. */
  aiRangeStop: (from: string, to: string, what: AiTask) =>
    invoke<void>("ai_range_stop", { from, to, what }),
  /** Stop: its queued work is dropped; what was done stays. */
  aiFolderStop: (volume: string, folder: string, what: AiTask) =>
    invoke<void>("ai_folder_stop", { volume, folder, what }),
  aiDuplicateDay: (date: string, seconds: number) =>
    invoke<DuplicateGroupDto[]>("ai_duplicate_day", { date, seconds }),
  /** Keep these; the rest of `group` become "not kept" (nothing is deleted). */
  aiKeepOfGroup: (keep: string[], group: string[]) =>
    invoke<void>("ai_keep_of_group", { keep, group }),
  /** `keeper`, `not_kept`, `not_duplicate`, or null to clear. */
  aiSetChoice: (ids: string[], choice: string | null) =>
    invoke<void>("ai_set_choice", { ids, choice }),
  aiTags: (id: string) => invoke<AiTagsDto>("ai_tags", { id }),
  /** Remove an AI tag for good, or (`keep`) make it your own keyword. */
  aiTagDecide: (id: string, tag: string, keep: boolean) =>
    invoke<void>("ai_tag_decide", { id, tag, keep }),
};

export const events = {
  thumbs: (f: (e: ThumbsReady) => void): Promise<UnlistenFn> =>
    listen<ThumbsReady>("render://thumbs", (e) => f(e.payload)),
  card: (f: (e: CardNotice) => void): Promise<UnlistenFn> =>
    listen<CardNotice>("device://card", (e) => f(e.payload)),
  edit: (f: (e: EditProgress) => void): Promise<UnlistenFn> =>
    listen<EditProgress>("edit://progress", (e) => f(e.payload)),
  importProgress: (f: (e: ImportProgress) => void): Promise<UnlistenFn> =>
    listen<ImportProgress>("import://progress", (e) => f(e.payload)),
  importDone: (f: (e: ImportResult) => void): Promise<UnlistenFn> =>
    listen<ImportResult>("import://done", (e) => f(e.payload)),
  maintProgress: (f: (e: MaintProgress) => void): Promise<UnlistenFn> =>
    listen<MaintProgress>("maint://progress", (e) => f(e.payload)),
  maintDone: (f: (e: MaintDone) => void): Promise<UnlistenFn> =>
    listen<MaintDone>("maint://done", (e) => f(e.payload)),
  libraryBackupProblem: (f: (e: string) => void): Promise<UnlistenFn> =>
    listen<string>("library-backup://problem", (e) => f(e.payload)),
  folderDone: (f: (e: FolderDone) => void): Promise<UnlistenFn> =>
    listen<FolderDone>("folder://done", (e) => f(e.payload)),
  folderSaved: (f: (e: FolderSaved) => void): Promise<UnlistenFn> =>
    listen<FolderSaved>("folder://saved", (e) => f(e.payload)),
  aiInstall: (f: (e: AiInstallProgress) => void): Promise<UnlistenFn> =>
    listen<AiInstallProgress>("ai://install", (e) => f(e.payload)),
  aiStatus: (f: () => void): Promise<UnlistenFn> => listen("ai://status", () => f()),
  facesInstall: (f: (e: AiInstallProgress) => void): Promise<UnlistenFn> =>
    listen<AiInstallProgress>("faces://install", (e) => f(e.payload)),
  facesStatus: (f: () => void): Promise<UnlistenFn> => listen("faces://status", () => f()),
  aircraftInstall: (f: (e: AiInstallProgress) => void): Promise<UnlistenFn> =>
    listen<AiInstallProgress>("aircraft://install", (e) => f(e.payload)),
  aircraftStatus: (f: () => void): Promise<UnlistenFn> => listen("aircraft://status", () => f()),
  aircraftBuiltInstall: (f: (e: AiInstallProgress) => void): Promise<UnlistenFn> =>
    listen<AiInstallProgress>("aircraft://built-install", (e) => f(e.payload)),
  aircraftRegister: (f: (e: RegisterProgress) => void): Promise<UnlistenFn> =>
    listen<RegisterProgress>("aircraft://register", (e) => f(e.payload)),
};

/** Ask the native dialog for a file, e.g. an application (null if cancelled). */
export async function pickFile(title: string): Promise<string | null> {
  const { open } = await import("@tauri-apps/plugin-dialog");
  const r = await open({ directory: false, multiple: false, title });
  return typeof r === "string" ? r : null;
}

/** Ask the native dialog for a sound file or a video (null if cancelled). */
export async function pickSound(title: string): Promise<string | null> {
  const { open } = await import("@tauri-apps/plugin-dialog");
  const sounds = ["mp3", "wav", "m4a", "aac", "flac", "ogg", "opus", "wma", "aif", "aiff"];
  const videos = ["mp4", "mov", "mts", "m2ts", "avi", "mkv", "wmv", "m4v", "mpg"];
  const r = await open({
    directory: false,
    multiple: false,
    title,
    filters: [{ name: "Sounds and videos", extensions: [...sounds, ...videos] }],
  });
  return typeof r === "string" ? r : null;
}

/** Ask the native dialog for a folder (null if cancelled). */
export async function pickFolder(title: string): Promise<string | null> {
  const { open } = await import("@tauri-apps/plugin-dialog");
  const r = await open({ directory: true, multiple: false, title });
  return typeof r === "string" ? r : null;
}

/** Ask the native dialog where to save an MP4 video (null if cancelled). */
export async function pickSaveVideo(title: string, defaultPath: string): Promise<string | null> {
  const { save } = await import("@tauri-apps/plugin-dialog");
  const r = await save({
    title,
    defaultPath,
    filters: [{ name: "MP4 video", extensions: ["mp4"] }],
  });
  return typeof r === "string" ? r : null;
}

/** Ask the native dialog where to save a CSV file (null if cancelled). */
export async function pickSaveCsv(title: string, defaultPath: string): Promise<string | null> {
  const { save } = await import("@tauri-apps/plugin-dialog");
  const r = await save({ title, defaultPath, filters: [{ name: "CSV", extensions: ["csv"] }] });
  return typeof r === "string" ? r : null;
}
