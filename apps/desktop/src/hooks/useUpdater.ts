import { useState, useCallback } from "react";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";

export type UpdateStatus =
  | "idle"
  | "checking"
  | "available"
  | "downloading"
  | "installing"
  | "up-to-date"
  | "error";

export interface UseUpdaterReturn {
  status: UpdateStatus;
  newVersion: string | null;
  progress: number | null;
  error: string | null;
  checkForUpdate: () => Promise<void>;
  installUpdate: () => Promise<void>;
}

export function useUpdater(): UseUpdaterReturn {
  const [status, setStatus] = useState<UpdateStatus>("idle");
  const [newVersion, setNewVersion] = useState<string | null>(null);
  const [progress, setProgress] = useState<number | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [pendingUpdate, setPendingUpdate] = useState<Update | null>(null);

  const checkForUpdate = useCallback(async () => {
    setStatus("checking");
    setError(null);
    setNewVersion(null);
    setProgress(null);

    try {
      const update = await check();

      if (update) {
        setNewVersion(update.version);
        setPendingUpdate(update);
        setStatus("available");
        console.log(`[Updater] New version available: ${update.version}`);
      } else {
        setStatus("up-to-date");
        console.log("[Updater] App is up to date");
      }
    } catch (err) {
      const message = err instanceof Error ? err.message : String(err);
      setError(message);
      setStatus("error");
      console.error("[Updater] Check failed:", message);
    }
  }, []);

  const installUpdate = useCallback(async () => {
    if (!pendingUpdate) return;

    setStatus("downloading");
    setProgress(0);

    try {
      let totalBytes = 0;
      let downloadedBytes = 0;

      await pendingUpdate.downloadAndInstall((event) => {
        switch (event.event) {
          case "Started":
            totalBytes = event.data.contentLength ?? 0;
            console.log(`[Updater] Download started: ${totalBytes} bytes`);
            break;
          case "Progress":
            downloadedBytes += event.data.chunkLength;
            if (totalBytes > 0) {
              const pct = Math.round((downloadedBytes / totalBytes) * 100);
              setProgress(pct);
            }
            break;
          case "Finished":
            setProgress(100);
            console.log("[Updater] Download finished");
            break;
        }
      });

      setStatus("installing");
      console.log("[Updater] Installing and relaunching...");

      // アプリを再起動して更新を適用
      await relaunch();
    } catch (err) {
      const message = err instanceof Error ? err.message : String(err);
      setError(message);
      setStatus("error");
      console.error("[Updater] Install failed:", message);
    }
  }, [pendingUpdate]);

  return {
    status,
    newVersion,
    progress,
    error,
    checkForUpdate,
    installUpdate,
  };
}
