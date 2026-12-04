import { useCallback, useEffect, useRef, useState } from "react";
import type { UpdateInfo } from "../bindings/UpdateInfo";
import { checkForUpdate, installUpdate } from "./api";
import { describeError } from "./describe";

export type UpdateState =
  | { kind: "none" }
  | { kind: "available"; info: UpdateInfo }
  | { kind: "installing"; info: UpdateInfo }
  | { kind: "failed"; info: UpdateInfo; message: string };

/**
 * New versions. Fileverge goes online only when `updateChecks` is true (it then checks once per
 * start) or when the user presses Check now. Nothing is installed without `install()`.
 */
export function useUpdates(updateChecks: boolean | null) {
  const [state, setState] = useState<UpdateState>({ kind: "none" });
  const checked = useRef(false);
  const installing = useRef(false);

  useEffect(() => {
    if (updateChecks !== true || checked.current) return;
    checked.current = true;
    // A check at start that fails, for example offline, says nothing.
    checkForUpdate().then(
      (info) => {
        if (info !== null && !installing.current) setState({ kind: "available", info });
      },
      () => undefined,
    );
  }, [updateChecks]);

  /** Resolves with what to tell the user, or null when the notice now shows a new version. */
  const checkNow = useCallback(async (): Promise<string | null> => {
    let info: UpdateInfo | null;
    try {
      info = await checkForUpdate();
    } catch (error) {
      return describeError(error);
    }
    if (installing.current) return "An update is being installed. Fileverge restarts when it is done.";
    if (info === null) {
      setState({ kind: "none" });
      return "You have the latest version.";
    }
    setState({ kind: "available", info });
    return null;
  }, []);

  const install = useCallback(() => {
    if (installing.current || (state.kind !== "available" && state.kind !== "failed")) return;
    installing.current = true;
    const { info } = state;
    setState({ kind: "installing", info });
    // On success Fileverge restarts, so only a failure comes back.
    installUpdate().catch((error: unknown) => {
      installing.current = false;
      setState({ kind: "failed", info, message: describeError(error) });
    });
  }, [state]);

  const later = useCallback(() => {
    if (!installing.current) setState({ kind: "none" });
  }, []);

  return { state, checkNow, install, later };
}
