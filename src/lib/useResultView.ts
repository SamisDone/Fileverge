import { useCallback, useEffect, useRef, useState } from "react";
import type { ResultQuery } from "../bindings/ResultQuery";
import type { ResultRow } from "../bindings/ResultRow";
import type { StatusCounts } from "../bindings/StatusCounts";
import { queryResults } from "./api";
import { describeError } from "./describe";

const PAGE_SIZE = 200;

export interface ResultView {
  /** Results matching the query; null until the first page arrives. */
  total: number | null;
  counts: StatusCounts | null;
  error: string | null;
  /** The row at a display position, or undefined while its page is loading. */
  rowAt: (position: number) => ResultRow | undefined;
  /** Requests the pages covering positions `[start, end)`. */
  load: (start: number, end: number) => void;
  retry: () => void;
}

interface State {
  generation: number;
  total: number | null;
  counts: StatusCounts | null;
  error: string | null;
  pages: ReadonlyMap<number, ResultRow[]>;
}

/**
 * Fetches a comparison's results page by page as they are needed, so only the visible part of a
 * large result set ever reaches the interface (PRD §17). When the query changes, the previous rows
 * stay on screen until the first page of the new query arrives; late responses are ignored.
 */
export function useResultView(id: string, query: ResultQuery): ResultView {
  const [state, setState] = useState<State>({
    generation: 0,
    total: null,
    counts: null,
    error: null,
    pages: new Map(),
  });
  const generation = useRef(0);
  const requested = useRef(new Set<number>());
  const current = useRef({ id, query });

  const fetchPage = useCallback((page: number) => {
    if (requested.current.has(page)) return;
    requested.current.add(page);
    const own = generation.current;
    const { id, query } = current.current;
    queryResults(id, query, page * PAGE_SIZE, PAGE_SIZE).then(
      (result) => {
        if (generation.current !== own) return;
        setState((s) => {
          const pages = new Map(s.generation === own ? s.pages : []);
          pages.set(page, result.rows);
          return { generation: own, total: result.total, counts: result.counts, error: null, pages };
        });
      },
      (error: unknown) => {
        if (generation.current !== own) return;
        requested.current.delete(page);
        setState((s) => ({ ...s, error: describeError(error) }));
      },
    );
  }, []);

  const reset = useCallback(() => {
    generation.current += 1;
    requested.current = new Set();
    fetchPage(0);
  }, [fetchPage]);

  const queryKey = JSON.stringify(query);
  useEffect(() => {
    current.current = { id, query: JSON.parse(queryKey) as ResultQuery };
    reset();
  }, [id, queryKey, reset]);

  const load = useCallback(
    (start: number, end: number) => {
      const last = Math.max(start, end - 1);
      for (let page = Math.floor(start / PAGE_SIZE); page <= Math.floor(last / PAGE_SIZE); page += 1) {
        fetchPage(page);
      }
    },
    [fetchPage],
  );

  const { pages, total, counts, error } = state;
  const rowAt = useCallback(
    (position: number) => pages.get(Math.floor(position / PAGE_SIZE))?.[position % PAGE_SIZE],
    [pages],
  );

  const retry = useCallback(() => {
    setState((s) => ({ ...s, error: null }));
    reset();
  }, [reset]);

  return { total, counts, error, rowAt, load, retry };
}
