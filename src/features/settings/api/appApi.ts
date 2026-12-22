import { getVersion } from "@tauri-apps/api/app";
import { z } from "zod";

/** Version of the running app, as set in `tauri.conf.json`. */
export async function getAppVersion(): Promise<string> {
  return z.string().parse(await getVersion());
}
