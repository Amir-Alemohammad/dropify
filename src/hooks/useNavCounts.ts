import { useMemo } from "react";

import { NavCounts } from "../services/library/NavCounts";
import type { NavCountTable } from "../types/view";
import { useLibraryTracks } from "./useLibraryTracks";

const navCounts = new NavCounts();

export function useNavCounts(): NavCountTable {
  const library = useLibraryTracks();
  return useMemo(() => navCounts.compute(library), [library]);
}
