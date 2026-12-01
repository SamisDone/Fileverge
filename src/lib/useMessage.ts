import { useEffect, useState } from "react";

export interface Message {
  text: string;
  error: boolean;
}

const MESSAGE_MS = 4000;

/** A short status message that clears itself, shown in the workspace's status bar. */
export function useMessage() {
  const [message, setMessage] = useState<Message | null>(null);
  useEffect(() => {
    if (message === null) return;
    const timer = setTimeout(() => {
      setMessage(null);
    }, MESSAGE_MS);
    return () => {
      clearTimeout(timer);
    };
  }, [message]);
  return [message, setMessage] as const;
}
