import { Component, type ReactNode } from "react";

interface State {
  error: Error | null;
}

/** Last line of defence: an unexpected interface error shows a message instead of a blank window. */
export class ErrorBoundary extends Component<{ children: ReactNode }, State> {
  override state: State = { error: null };

  static getDerivedStateFromError(error: Error): State {
    return { error };
  }

  override render() {
    if (this.state.error === null) return this.props.children;
    return (
      <div role="alert" className="mx-auto max-w-[640px] p-6">
        <h1 className="text-[15px] font-semibold text-unable">Fileverge ran into a problem</h1>
        <p className="mt-2">
          The window hit an unexpected error. Your files were not touched: Fileverge only reads them.
        </p>
        <p className="selectable mt-2 font-mono text-[12px] break-all text-muted">
          {this.state.error.message}
        </p>
        <button
          type="button"
          onClick={() => {
            window.location.reload();
          }}
          className="mt-4 h-8 rounded bg-accent px-4 font-semibold text-accent-text hover:brightness-110"
        >
          Reload window
        </button>
      </div>
    );
  }
}
