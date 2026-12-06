// Exact historical Rust source-fragment checks, insensitive to rustfmt.
// Preserve identifiers, literals, punctuation and operand order.
export function hasRustFragment(source, fragment) {
  const tokens = fragment.match(/"(?:\\.|[^"\\])*"|[A-Za-z_]\w*|\d+|::|=>|==|!=|<=|>=|&&|\|\||\.\.|[^\s]/g) ?? [];
  if (!tokens.length) throw Error('Empty Rust source contract');
  const escape = token => token.replace(/[.*+?^\x24{}()|[\]\\]/g, '\\$&');
  const pattern = tokens.map((token, i) => {
    if (token === '}' && tokens[i - 1] !== ',') return ',?\\s*\\}';
    if (/^\w+$/.test(token)) return '\\b' + token + '\\b';
    return escape(token);
  }).join('\\s*');
  return new RegExp(pattern).test(source);
}
