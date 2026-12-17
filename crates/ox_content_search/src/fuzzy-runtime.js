// Internal matching is synchronous, so all comparisons reuse these two bands.
const FUZZY_ROWS = [new Uint8Array(7), new Uint8Array(7)];

function fuzzyWeight(query, term) {
  if (query.length < MIN_FUZZY_MATCH_LENGTH || term.length < MIN_FUZZY_MATCH_LENGTH) return 0;
  const maxDistance = Math.max(query.length, term.length) >= 6 ? 2 : 1;
  if (Math.abs(query.length - term.length) > maxDistance) return 0;

  let start = 0;
  let queryEnd = query.length;
  let termEnd = term.length;
  // Short-token matching historically permits a distance-two final cell when
  // every row still contains a distance-one prefix. Keep its untrimmed rows.
  if (maxDistance === 2) {
    while (
      start < queryEnd &&
      start < termEnd &&
      query.charCodeAt(start) === term.charCodeAt(start)
    )
      start++;
    while (
      queryEnd > start &&
      termEnd > start &&
      query.charCodeAt(queryEnd - 1) === term.charCodeAt(termEnd - 1)
    ) {
      queryEnd--;
      termEnd--;
    }
  }
  const rows = queryEnd - start;
  const columns = termEnd - start;
  if (rows === 0 || columns === 0) {
    const distance = Math.max(rows, columns);
    return distance === 1 ? 0.65 : distance === 2 ? 0.4 : 0;
  }

  const outside = maxDistance + 1;
  const center = maxDistance + 1;
  let previous = FUZZY_ROWS[0];
  let current = FUZZY_ROWS[1];
  previous.fill(outside);
  for (let column = 0; column <= Math.min(columns, maxDistance); column++)
    previous[center + column] = column;
  for (let row = 1; row <= rows; row++) {
    current.fill(outside);
    let rowMin = outside;
    const queryCode = query.charCodeAt(start + row - 1);
    for (
      let column = Math.max(0, row - maxDistance);
      column <= Math.min(columns, row + maxDistance);
      column++
    ) {
      const at = column + center - row;
      const value =
        column === 0
          ? row
          : Math.min(
              previous[at + 1] + 1,
              current[at - 1] + 1,
              previous[at] + (queryCode === term.charCodeAt(start + column - 1) ? 0 : 1),
            );
      current[at] = value;
      if (value < rowMin) rowMin = value;
    }
    if (rowMin > maxDistance) return 0;
    const swap = previous;
    previous = current;
    current = swap;
  }
  const distance = previous[columns + center - rows];
  return distance === 1 ? 0.65 : distance === 2 ? 0.4 : 0;
}

// Preserve posting order for equal scores and match explanations. Build
// buckets only for autocomplete, and reuse the key array for fuzzy queries.
let vocabulary;
let prefixBuckets;
function terms(index) {
  return (vocabulary ??= Object.keys(index.index));
}
function prefixTerms(index, prefix) {
  if (!prefixBuckets) {
    prefixBuckets = new Map();
    for (const term of terms(index)) {
      const key = term.slice(0, 2);
      let bucket = prefixBuckets.get(key);
      if (!bucket) prefixBuckets.set(key, (bucket = []));
      bucket.push(term);
    }
  }
  return prefixBuckets.get(prefix.slice(0, 2)) || [];
}
