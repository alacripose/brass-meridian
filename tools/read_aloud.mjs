export function reviewReadAloud(text, options = {}) {
  const tokens = options.tokens !== false;
  const issues = [];
  const matches = [...text.toLowerCase().matchAll(/[a-z0-9']+/g)];
  for (let index = 1; index < matches.length; index += 1) {
    const current = matches[index];
    const previous = matches[index - 1];
    if (current[0] !== previous[0] || current[0].length < 2) continue;
    const gap = text.slice(previous.index + previous[0].length, current.index);
    if (gap.trim()) continue;
    issues.push({ kind: "read-aloud", code: "read-aloud: repeated-word", detail: current[0], text: "", refusal: "read-aloud-refused" });
  }
  for (const pair of [["(", ")"], ["[", "]"], ["{", "}"]]) {
    const open = text.split(pair[0]).length - 1;
    const close = text.split(pair[1]).length - 1;
    if (open !== close) {
      issues.push({ kind: "read-aloud", code: "read-aloud: unbalanced", detail: pair[0] + pair[1], text: "", refusal: "read-aloud-refused" });
    }
  }
  const scan = (pattern, code) => {
    for (const match of text.matchAll(pattern)) {
      issues.push({ kind: "read-aloud", code, detail: match[0], text: "", refusal: "read-aloud-refused" });
    }
  };
  scan(/[@&*{}|~^=]/g, "read-aloud: symbol");
  scan(/ +[,.;:!?]/g, "read-aloud: spacing");
  if (tokens) scan(/[A-Za-z]+[0-9][A-Za-z0-9]*/g, "read-aloud: token");
  scan(/[;!?,][A-Za-z]/g, "read-aloud: punctuation");
  scan(/[.][A-Z]/g, "read-aloud: punctuation");
  return issues;
}
