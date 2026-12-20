export type DiffLine = { kind: "same" | "added" | "removed"; text: string };
/** A run of unchanged lines left out, with how many there were. */
export type DiffGap = { kind: "gap"; count: number };

/** Unchanged lines kept around each change. */
const CONTEXT = 2;

/** Line diff by longest common subsequence: exam sources are small. */
export function diffLines(before: string, after: string): (DiffLine | DiffGap)[] {
  const split = (text: string) => (text ? text.replace(/\r\n/g, "\n").split("\n") : []);
  const a = split(before);
  const b = split(after);
  const n = a.length;
  const m = b.length;
  const lcs = Array.from({ length: n + 1 }, () => new Uint32Array(m + 1));
  for (let i = n - 1; i >= 0; i--) {
    for (let j = m - 1; j >= 0; j--) {
      lcs[i][j] = a[i] === b[j] ? lcs[i + 1][j + 1] + 1 : Math.max(lcs[i + 1][j], lcs[i][j + 1]);
    }
  }

  const lines: DiffLine[] = [];
  let i = 0;
  let j = 0;
  while (i < n || j < m) {
    if (i < n && j < m && a[i] === b[j]) {
      lines.push({ kind: "same", text: a[i++] });
      j++;
    } else if (j < m && (i === n || lcs[i][j + 1] >= lcs[i + 1][j])) {
      lines.push({ kind: "added", text: b[j++] });
    } else {
      lines.push({ kind: "removed", text: a[i++] });
    }
  }

  const near = lines.map((_, k) =>
    lines.slice(Math.max(0, k - CONTEXT), k + CONTEXT + 1).some((line) => line.kind !== "same"),
  );
  const out: (DiffLine | DiffGap)[] = [];
  for (let k = 0; k < lines.length; k++) {
    if (near[k]) {
      out.push(lines[k]);
      continue;
    }
    const last = out[out.length - 1];
    if (last?.kind === "gap") last.count++;
    else out.push({ kind: "gap", count: 1 });
  }
  return out;
}
