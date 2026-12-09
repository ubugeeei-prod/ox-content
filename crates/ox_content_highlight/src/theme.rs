//! Mapping from tree-sitter capture names to the renderer's CSS variables.
//!
//! The emitted colors are `--octc-syntax-*` custom properties with a baked-in
//! GitHub Dark fallback. That is what lets one build serve both light and
//! dark: the HTML is generated once and the properties resolve per color
//! scheme. Every `@ox-content/theme-color-*` package defines the matching
//! `syntax-*` tokens.

/// Capture names requested from every grammar.
///
/// Grammars do not agree on a vocabulary. The tree-sitter organisation's own
/// queries say `@function.method` and `@variable.parameter`; queries written
/// for nvim-treesitter say `@method`, `@parameter`, `@conditional`, `@repeat`,
/// `@boolean` and `@field`, and later revisions of the same convention say
/// `@variable.member` and `@markup.heading`. A name missing from this list is
/// not an error anywhere: the capture simply resolves to nothing and the text
/// stays at the foreground color, which is how `if` in Lua, `true` in YAML and
/// `import` in Scala all shipped unhighlighted. Every spelling a bundled
/// grammar uses therefore has to be listed, and `capture_tests` fails when a
/// grammar introduces one that is neither listed nor deliberately left plain.
///
/// Tree-sitter matches a capture to the entry sharing the most dot-separated
/// parts with it, so `@keyword.control.import` needs no entry of its own —
/// `keyword` claims it — and a more specific entry such as
/// `string.special.key` wins over `string` wherever it applies.
///
/// A bare `@variable` is deliberately absent. Listing it would not change
/// what an identifier looks like — it has no color of its own — but it would
/// make every local definition remember "variable" as its highlight, and
/// tree-sitter paints each later reference with what the definition
/// remembered. `const [count, setCount] = useState(0)` followed by
/// `setCount(1)` then showed a call that was not function-colored.
///
/// `embedded` and `none` are listed for the opposite reason: they carry no
/// color, and that is their job. An interpolation inside a string is code,
/// so its region has to start a run that resets to the foreground instead of
/// inheriting the string around it.
///
/// Order matters only between entries that tie. `@keyword.function` shares
/// one part with `keyword` and one with `function`, and tree-sitter keeps the
/// first of the two it meets — so `keyword` is listed ahead of everything
/// else, or `func` in Swift and `function` in Lua are painted as functions.
pub const CAPTURE_NAMES: &[&str] = &[
    "keyword",
    "attribute",
    "boolean",
    "char",
    "character",
    "character.special",
    "comment",
    "conditional",
    "constant",
    "constant.builtin",
    "constructor",
    "debug",
    "define",
    "delimiter",
    "diff.delta",
    "diff.minus",
    "diff.plus",
    "embedded",
    "escape",
    "exception",
    "field",
    "float",
    "function",
    "function.builtin",
    "function.method",
    "include",
    "label",
    "macro",
    "markup.bold",
    "markup.heading",
    "markup.italic",
    "markup.link",
    "markup.link.label",
    "markup.link.url",
    "markup.list",
    "markup.quote",
    "markup.raw",
    "markup.strikethrough",
    "markup.strong",
    "method",
    "module",
    "namespace",
    "none",
    "number",
    "operator",
    "parameter",
    "preproc",
    "property",
    "punctuation",
    "punctuation.bracket",
    "punctuation.delimiter",
    "punctuation.special",
    "repeat",
    "selector",
    "storageclass",
    "string",
    "string.escape",
    "string.regex",
    "string.regexp",
    "string.special",
    "string.special.key",
    "string.special.path",
    "string.special.symbol",
    "string.special.url",
    "structure",
    "symbol",
    "tag",
    "tag.attribute",
    "tag.delimiter",
    "text.emphasis",
    "text.literal",
    "text.reference",
    "text.strong",
    "text.title",
    "text.uri",
    "type",
    "type.builtin",
    "type.qualifier",
    "union",
    "variable.builtin",
    "variable.member",
    "variable.parameter",
];

/// One CSS variable: its `--octc-syntax-` suffix and the fallback color.
///
/// `via` names a second variable to try before the literal fallback. The diff
/// tokens use it: a color scheme written before they existed defines neither,
/// and should keep painting additions with its string color and removals with
/// its keyword color — what those lines resolved to before — rather than drop
/// to the GitHub Dark literal on a palette it does not belong to.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Token {
    pub name: &'static str,
    pub via: Option<&'static str>,
    pub fallback: &'static str,
}

impl Token {
    const fn new(name: &'static str, fallback: &'static str) -> Self {
        Self { name, via: None, fallback }
    }

    const fn via(name: &'static str, via: &'static str, fallback: &'static str) -> Self {
        Self { name, via: Some(via), fallback }
    }
}

pub const FOREGROUND: Token = Token::new("foreground", "#e6edf3");
pub const BACKGROUND: Token = Token::new("background", "#0d1117");

pub const COMMENT: Token = Token::new("token-comment", "#8b949e");
const CONSTANT: Token = Token::new("token-constant", "#79c0ff");
const FUNCTION: Token = Token::new("token-function", "#d2a8ff");
const KEYWORD: Token = Token::new("token-keyword", "#ff7b72");
const PARAMETER: Token = Token::new("token-parameter", "#ffa657");
const PUNCTUATION: Token = Token::new("token-punctuation", "#c9d1d9");
const STRING: Token = Token::new("token-string", "#a5d6ff");
const LINK: Token = Token::new("token-link", "#a5d6ff");
const INSERTED: Token = Token::via("token-inserted", "token-string", "#7ee787");
const DELETED: Token = Token::via("token-deleted", "token-keyword", "#ffa198");

/// The variable a capture paints with, or `None` to leave it at the
/// foreground color.
pub fn token_for(capture: &str) -> Option<Token> {
    Some(match capture {
        "comment" | "markup.quote" | "markup.strikethrough" => COMMENT,
        "boolean"
        | "character.special"
        | "constant"
        | "constant.builtin"
        | "escape"
        | "float"
        | "number"
        | "string.escape"
        | "string.special.key"
        | "string.special.symbol"
        | "symbol"
        | "type"
        | "type.builtin"
        | "structure"
        | "union" => CONSTANT,
        "attribute" | "field" | "module" | "namespace" | "property" | "tag.attribute"
        | "variable.builtin" | "variable.member" => CONSTANT,
        "constructor" | "function" | "function.builtin" | "function.method" | "macro"
        | "method" | "selector" => FUNCTION,
        "conditional" | "debug" | "define" | "exception" | "include" | "keyword" | "label"
        | "operator" | "preproc" | "repeat" | "storageclass" | "tag" | "type.qualifier" => KEYWORD,
        "parameter" | "variable.parameter" => PARAMETER,
        "delimiter"
        | "markup.list"
        | "punctuation"
        | "punctuation.bracket"
        | "punctuation.delimiter"
        | "punctuation.special"
        | "tag.delimiter" => PUNCTUATION,
        "char" | "character" | "string" | "string.regex" | "string.regexp" | "string.special" => {
            STRING
        }
        "diff.plus" => INSERTED,
        "diff.minus" => DELETED,
        "diff.delta" => CONSTANT,
        // Markdown's grammars speak nvim-treesitter's capture vocabulary
        // rather than the names every other grammar here uses, in both its
        // older `@text.*` and newer `@markup.*` spellings.
        "markup.heading" | "text.title" => FUNCTION,
        "markup.raw" | "text.literal" => STRING,
        "markup.link"
        | "markup.link.label"
        | "markup.link.url"
        | "string.special.path"
        | "string.special.url"
        | "text.reference"
        | "text.uri" => LINK,
        "markup.bold" | "markup.italic" | "markup.strong" | "text.emphasis" | "text.strong" => {
            CONSTANT
        }
        // `embedded`, `none` and anything unlisted: the foreground color.
        _ => return None,
    })
}

/// Writes `color:var(--octc-syntax-NAME, FALLBACK)` into `out`.
pub fn push_color(out: &mut String, token: Token) {
    out.push_str("color:var(--octc-syntax-");
    out.push_str(token.name);
    out.push_str(", ");
    if let Some(via) = token.via {
        out.push_str("var(--octc-syntax-");
        out.push_str(via);
        out.push_str(", ");
        out.push_str(token.fallback);
        out.push(')');
    } else {
        out.push_str(token.fallback);
    }
    out.push(')');
}
