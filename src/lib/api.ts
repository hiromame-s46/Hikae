// Tauri のコマンド呼び出し。ブラウザで `npm run dev` したときは見本データで動く。
import type {
  Access,
  AppRef,
  Category,
  CategoryColor,
  ClipDetail,
  ClipSummary,
  Environment,
  Filter,
  GlassShape,
  PanelShown,
  PasteMethod,
  Separator,
  Settings,
} from "./types";

export interface Events {
  "clips-changed": void;
  "panel-shown": PanelShown;
  "quick-release": number;
  /** 呼び出しキーを押したまま、もう一度押した（次の候補へ） */
  "panel-cycle": number;
  "settings-changed": void;
  "categories-changed": void;
  /** 画像の文字を読み取り終えた（項目の ID） */
  "clip-updated": number;
  /** 貼り付けた（使った方法） */
  pasted: PasteMethod;
  /** はじめの案内を、このページへ移す */
  "welcome-step": string;
}

type ClipRef = Pick<ClipSummary, "id" | "createdAt">;
type Delivery = "paste" | "copy";

export interface Api {
  listClips(query: string, filter: Filter, offset: number, limit: number): Promise<ClipSummary[]>;
  getClip(id: number): Promise<ClipDetail | null>;
  useClip(selection: ClipRef, mode: Delivery, session: number): Promise<void>;
  useClips(selection: ClipRef[], separator: Separator, horizontal: boolean, mode: Delivery, session: number): Promise<void>;
  pasteText(text: string, mode: Delivery, session: number): Promise<void>;
  openUrl(url: string): Promise<void>;
  togglePin(id: number): Promise<void>;
  deleteClip(id: number): Promise<void>;
  clearHistory(includePinned: boolean): Promise<void>;
  listCategories(): Promise<Category[]>;
  createCategory(name: string, color: CategoryColor): Promise<number>;
  updateCategory(id: number, name: string, color: CategoryColor): Promise<void>;
  deleteCategory(id: number): Promise<void>;
  reorderCategories(ids: number[]): Promise<void>;
  setClipCategory(id: number, categoryId: number | null): Promise<void>;
  hidePanel(): Promise<void>;
  openSettings(): Promise<void>;
  getEnvironment(): Promise<Environment>;
  openAccessibilitySettings(): Promise<void>;
  requestAccessibility(): Promise<Access>;
  resetAccessibility(): Promise<Access>;
  /** はじめの案内を開く。step で途中のページから（"permission" = 貼り付けの許可） */
  openWelcome(step?: "key" | "permission" | "try"): Promise<void>;
  finishOnboarding(launchAtLogin: boolean): Promise<void>;
  copyText(text: string): Promise<void>;
  panelReady(): Promise<void>;
  watchRelease(session: number): Promise<void>;
  getSettings(): Promise<Settings>;
  updateSettings(settings: Settings): Promise<Settings>;
  setLaunchAtLogin(enabled: boolean): Promise<boolean>;
  recentSources(): Promise<AppRef[]>;
  suspendShortcut(suspended: boolean): Promise<void>;
  logFromUi(message: string): Promise<void>;
  /** パネルのすりガラスをこの形に敷く（null で隠す） */
  setGlassShape(shape: GlassShape | null): Promise<void>;
  closeWindow(): Promise<void>;
  imageSrc(path: string): string;
  on<E extends keyof Events>(event: E, cb: (payload: Events[E]) => void): Promise<() => void>;
}

const isTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

async function createTauriApi(): Promise<Api> {
  const { invoke, convertFileSrc } = await import("@tauri-apps/api/core");
  const { listen } = await import("@tauri-apps/api/event");
  const { getCurrentWindow } = await import("@tauri-apps/api/window");
  return {
    listClips: (query, filter, offset, limit) => invoke("list_clips", { query, filter, offset, limit }),
    getClip: (id) => invoke("get_clip", { id }),
    useClip: (selection, mode, session) => invoke("use_clip", { selection, mode, session }),
    useClips: (selection, separator, horizontal, mode, session) => invoke("use_clips", { selection, separator, horizontal, mode, session }),
    pasteText: (text, mode, session) => invoke("paste_text", { text, mode, session }),
    openUrl: (url) => invoke("open_url", { url }),
    togglePin: (id) => invoke("toggle_pin", { id }),
    deleteClip: (id) => invoke("delete_clip", { id }),
    clearHistory: (includePinned) => invoke("clear_history", { includePinned }),
    listCategories: () => invoke("list_categories"),
    createCategory: (name, color) => invoke("create_category", { name, color }),
    updateCategory: (id, name, color) => invoke("update_category", { id, name, color }),
    deleteCategory: (id) => invoke("delete_category", { id }),
    reorderCategories: (ids) => invoke("reorder_categories", { ids }),
    setClipCategory: (id, categoryId) => invoke("set_clip_category", { id, categoryId }),
    hidePanel: () => invoke("hide_panel"),
    openSettings: () => invoke("open_settings"),
    getEnvironment: () => invoke("get_environment"),
    openAccessibilitySettings: () => invoke("open_accessibility_settings"),
    requestAccessibility: () => invoke("request_accessibility"),
    resetAccessibility: () => invoke("reset_accessibility"),
    openWelcome: (step) => invoke("open_welcome", { step: step ?? null }),
    finishOnboarding: (launchAtLogin) => invoke("finish_onboarding", { launchAtLogin }),
    copyText: (text) => invoke("copy_text", { text }),
    panelReady: () => invoke("panel_ready"),
    watchRelease: (session) => invoke("watch_release", { session }),
    getSettings: () => invoke("get_settings"),
    updateSettings: (settings) => invoke("update_settings", { settings }),
    setLaunchAtLogin: (enabled) => invoke("set_launch_at_login", { enabled }),
    recentSources: () => invoke("recent_sources"),
    suspendShortcut: (suspended) => invoke("suspend_shortcut", { suspended }),
    logFromUi: (message) => invoke("log_from_ui", { message }),
    setGlassShape: (shape) => invoke("set_glass_shape", { shape }),
    closeWindow: () => getCurrentWindow().close(),
    imageSrc: (path) => convertFileSrc(path),
    on: (event, cb) => listen(event, (e) => cb(e.payload as never)),
  };
}

export const api: Api = isTauri ? await createTauriApi() : (await import("./mock")).mockApi;
