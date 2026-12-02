import { state } from "../../state";
import { esc } from "../util";
import { render } from "../render";
import { toast } from "../toast";
import { logFiles, clearLogFile, clearAllLogFiles, setLogsConfig } from "../../ipc/commands";

export const LOG_SIZE_OPTIONS = [50, 100, 250, 500, 1000];

export function fmtBytes(n: number): string {
  if (n < 1024) return n + " B";
  const units = ["KB", "MB", "GB", "TB"];
  let v = n / 1024;
  let i = 0;
  while (v >= 1024 && i < units.length - 1) { v /= 1024; i++; }
  return (v >= 100 ? v.toFixed(0) : v.toFixed(1)) + " " + units[i];
}

function fmtAgo(secs: number): string {
  if (!secs) return "";
  const d = Math.max(0, Date.now() / 1000 - secs);
  if (d < 60) return "just now";
  if (d < 3600) return Math.floor(d / 60) + "m ago";
  if (d < 86400) return Math.floor(d / 3600) + "h ago";
  return Math.floor(d / 86400) + "d ago";
}

export function logsTotal(): number {
  return (state.logs?.files ?? []).reduce((sum, f) => sum + f.size, 0);
}

export async function loadLogs(): Promise<void> {
  try {
    state.logs = await logFiles();
  } catch { /* keep previous */ }
}

export async function openLogs(): Promise<void> {
  state.modal = "logs";
  state.logsConfirmAll = false;
  render();
  await loadLogs();
  render();
}

export function closeLogs(): void {
  state.modal = null;
  state.logsConfirmAll = false;
  render();
}

export async function clearLog(name: string): Promise<void> {
  const before = state.logs?.files.find((f) => f.name === name)?.size ?? 0;
  try {
    state.logs = await clearLogFile(name);
    toast({ type: "success", title: "Cleared " + name, msg: "Freed " + fmtBytes(before) });
  } catch (e) {
    toast({ type: "error", title: "Couldn't clear " + name, msg: String(e) });
  }
  render();
}

export async function clearAllLogs(): Promise<void> {
  if (!state.logsConfirmAll) {
    state.logsConfirmAll = true;
    render();
    setTimeout(() => { if (state.logsConfirmAll) { state.logsConfirmAll = false; render(); } }, 4000);
    return;
  }
  state.logsConfirmAll = false;
  const before = logsTotal();
  try {
    state.logs = await clearAllLogFiles();
    toast({ type: "success", title: "Logs cleared", msg: "Freed " + fmtBytes(before - logsTotal()) });
  } catch (e) {
    toast({ type: "error", title: "Couldn't clear logs", msg: String(e) });
  }
  render();
}

async function saveLogsConfig(autoTrim: boolean, maxSizeMb: number): Promise<void> {
  const prev = state.logs;
  if (prev) state.logs = { ...prev, config: { auto_trim: autoTrim, max_size_mb: maxSizeMb } };
  render();
  try {
    state.logs = await setLogsConfig(autoTrim, maxSizeMb);
  } catch (e) {
    state.logs = prev;
    toast({ type: "error", title: "Couldn't change log settings", msg: String(e) });
  }
  render();
}

export function toggleLogsAutoTrim(): void {
  const c = state.logs?.config ?? { auto_trim: true, max_size_mb: 100 };
  saveLogsConfig(!c.auto_trim, c.max_size_mb);
}

export function setLogsMaxSize(mb: number): void {
  const c = state.logs?.config ?? { auto_trim: true, max_size_mb: 100 };
  if (!Number.isFinite(mb) || mb === c.max_size_mb) return;
  saveLogsConfig(c.auto_trim, mb);
}

export function logsModal(): string {
  const view = state.logs;
  const limit = (view?.config.max_size_mb ?? 100) * 1024 * 1024;
  const rows = !view
    ? '<div class="proc-empty">Loading…</div>'
    : view.files.length === 0
      ? '<div class="proc-empty">No log files yet.</div>'
      : view.files.map((f) => {
          const over = f.size > limit;
          return (
            '<div class="proc-row log-row"><div class="proc-info">' +
            '<div class="proc-name">' + esc(f.name) + "</div>" +
            '<div class="log-meta"><span class="log-size' + (over ? " over" : "") + '">' + fmtBytes(f.size) + "</span>" +
            (f.modified ? " · " + fmtAgo(f.modified) : "") + "</div></div>" +
            '<div class="proc-actions"><button class="btn-xs" data-action="log-clear" data-name="' + esc(f.name) + '"' +
            (f.size === 0 ? " disabled" : "") + ">Clear</button></div></div>"
          );
        }).join("");
  return (
    '<div class="ns-overlay" data-action="logs-overlay-click" role="dialog" aria-modal="true" aria-labelledby="logs-title">' +
    '<div class="ns-card">' +
    '<div class="ns-head"><h2 class="ns-title" id="logs-title">Log files</h2>' +
    '<button class="icon-btn" data-action="close-logs" aria-label="Close">\xd7</button></div>' +
    '<div class="ns-body">' +
    '<div class="proc-toolbar">' +
    '<span class="proc-toolbar-label">' + fmtBytes(logsTotal()) + " in <code>" + esc(view?.dir ?? "~/laralux/log") + "</code></span>" +
    '<span class="spacer"></span>' +
    '<button class="btn-sm" data-action="logs-refresh">Refresh</button>' +
    '<button class="btn-sm' + (state.logsConfirmAll ? " danger" : "") + '" data-action="logs-clear-all">' +
    (state.logsConfirmAll ? "Click again to clear all" : "Clear all") + "</button></div>" +
    '<div class="log-list">' + rows + "</div>" +
    "</div></div></div>"
  );
}
