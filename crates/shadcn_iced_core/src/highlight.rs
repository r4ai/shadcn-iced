//! Syntax highlighting for code blocks.
//!
//! A small lexer for the languages that documentation shows the most (Rust,
//! TOML, shell, JavaScript / TypeScript and JSON), with no dependency: it
//! keeps a copied code block small and adds nothing to the size of a web
//! build, unlike a full grammar engine. It finds keywords, strings,
//! numbers, comments, functions, types and so on, and [`color`] gives them
//! the colors of the GitHub themes that the shadcn/ui documentation
//! highlights its code with (`github-light` and `github-dark-default`),
//! while plain text keeps the foreground of the theme.
//!
//! ```
//! use shadcn_iced_core::highlight::{Language, Token, highlight};
//!
//! let lines = highlight(Language::Rust, "let x = 42;");
//! let tokens: Vec<_> = lines[0].iter().map(|(range, token)| (&"let x = 42;"[range.clone()], *token)).collect();
//!
//! assert_eq!(tokens[0], ("let", Token::Keyword));
//! assert!(tokens.contains(&("42", Token::Number)));
//! ```
use crate::theme::tokens;

use iced::{Color, Theme};

use std::ops::Range;

/// The kind of a piece of code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Token {
    /// Anything else, in the color of the text.
    Plain,
    /// `fn`, `let`, `if`, `const`, `export`, ...
    Keyword,
    /// A string or a character literal.
    String,
    /// A number.
    Number,
    /// `true`, `false`, `null`, `None`, `self`, ...
    Constant,
    /// A comment.
    Comment,
    /// A function or a macro being called or defined, or a command.
    Function,
    /// A type, or a section of a TOML file.
    Type,
    /// A shell variable (`$HOME`).
    Variable,
    /// A key of a JSON object or of a TOML table.
    Property,
}

/// A language that [`Highlighter`] knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Language {
    /// Rust.
    Rust,
    /// TOML, e.g. `Cargo.toml`.
    Toml,
    /// A shell (`sh`, `bash`, `zsh`), e.g. terminal commands.
    Shell,
    /// JavaScript or TypeScript, with JSX.
    JavaScript,
    /// JSON (with comments).
    Json,
}

impl Language {
    /// Finds a language by one of its usual names (those of Shiki and
    /// Markdown code fences), e.g. `rust`, `rs`, `toml`, `bash`, `sh`,
    /// `shell`, `ts`, `tsx`, `js` or `json`.
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name.to_ascii_lowercase().as_str() {
            "rust" | "rs" => Language::Rust,
            "toml" => Language::Toml,
            "sh" | "bash" | "zsh" | "shell" | "shellscript" | "console" | "terminal" => {
                Language::Shell
            }
            "js" | "jsx" | "mjs" | "cjs" | "javascript" | "ts" | "tsx" | "mts" | "typescript" => {
                Language::JavaScript
            }
            "json" | "jsonc" | "json5" => Language::Json,
            _ => return None,
        })
    }

    fn keywords(self) -> &'static [&'static str] {
        match self {
            Language::Rust => &[
                "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else",
                "enum", "extern", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod",
                "move", "mut", "pub", "ref", "return", "static", "struct", "super", "trait",
                "type", "unsafe", "use", "where", "while", "yield",
            ],
            Language::JavaScript => &[
                "abstract",
                "as",
                "async",
                "await",
                "break",
                "case",
                "catch",
                "class",
                "const",
                "continue",
                "debugger",
                "declare",
                "default",
                "delete",
                "do",
                "else",
                "enum",
                "export",
                "extends",
                "finally",
                "for",
                "from",
                "function",
                "get",
                "if",
                "implements",
                "import",
                "in",
                "instanceof",
                "interface",
                "keyof",
                "let",
                "new",
                "of",
                "private",
                "protected",
                "public",
                "readonly",
                "return",
                "satisfies",
                "set",
                "static",
                "switch",
                "throw",
                "try",
                "type",
                "typeof",
                "var",
                "void",
                "while",
                "with",
                "yield",
            ],
            Language::Shell => &[
                "case", "do", "done", "elif", "else", "esac", "export", "fi", "for", "function",
                "if", "in", "local", "return", "select", "then", "until", "while",
            ],
            Language::Toml | Language::Json => &[],
        }
    }

    fn constants(self) -> &'static [&'static str] {
        match self {
            Language::Rust => &["true", "false", "self", "Self", "None", "Some", "Ok", "Err"],
            Language::JavaScript => &[
                "true",
                "false",
                "null",
                "undefined",
                "this",
                "super",
                "NaN",
                "Infinity",
            ],
            Language::Toml | Language::Json => &["true", "false", "null", "inf", "nan"],
            Language::Shell => &[],
        }
    }

    fn types(self) -> &'static [&'static str] {
        match self {
            Language::Rust => &[
                "bool", "char", "str", "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16",
                "i32", "i64", "i128", "isize", "f32", "f64",
            ],
            Language::JavaScript => &[
                "any", "bigint", "boolean", "never", "number", "object", "string", "symbol",
                "unknown",
            ],
            _ => &[],
        }
    }

    fn line_comment(self) -> &'static [&'static str] {
        match self {
            Language::Rust | Language::JavaScript | Language::Json => &["//"],
            Language::Toml | Language::Shell => &["#"],
        }
    }

    fn block_comments(self) -> bool {
        matches!(self, Language::Rust | Language::JavaScript | Language::Json)
    }

    fn quotes(self) -> &'static [char] {
        match self {
            Language::Rust => &['"', '\''],
            Language::Json => &['"'],
            Language::JavaScript => &['"', '\'', '`'],
            Language::Toml | Language::Shell => &['"', '\''],
        }
    }

    /// Whether strings opened with `quote` may span several lines.
    fn multiline(self, quote: char, triple: bool) -> bool {
        match self {
            Language::Rust => quote == '"',
            Language::JavaScript => quote == '`',
            Language::Toml => triple,
            Language::Shell => true,
            Language::Json => false,
        }
    }

    /// Whether a backslash escapes the next character in strings opened
    /// with `quote`.
    fn escapes(self, quote: char) -> bool {
        !(matches!(self, Language::Shell | Language::Toml) && quote == '\'')
    }
}

/// What a [`Highlighter`] is in the middle of, at the end of a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum State {
    #[default]
    Code,
    /// A block comment, with its depth (Rust comments nest).
    BlockComment(u32),
    /// A Rust raw string, with the number of `#` that close it.
    RawString(u32),
    String {
        quote: char,
        triple: bool,
    },
}

/// Highlights code line by line, keeping track of comments and strings
/// that span several lines.
#[derive(Debug, Clone)]
pub struct Highlighter {
    language: Language,
    state: State,
    /// Whether a shell prompt (`$ `) was seen: the lines without one are
    /// the output of the commands.
    session: bool,
}

impl Highlighter {
    /// Creates a [`Highlighter`] at the start of some code.
    pub fn new(language: Language) -> Self {
        Self {
            language,
            state: State::Code,
            session: false,
        }
    }

    /// Splits the next line into contiguous ranges of bytes with their
    /// [`Token`]. The ranges cover the whole line.
    pub fn line(&mut self, line: &str) -> Vec<(Range<usize>, Token)> {
        if self.language == Language::Shell {
            if line.trim_start().starts_with("$ ") {
                // A prompt ends whatever the previous lines left open.
                self.session = true;
                self.state = State::Code;
            } else if self.session {
                // Output: no code, and no string spans it.
                self.state = State::Code;
                let mut spans = Vec::new();
                fill(&mut spans, line.len());
                return spans;
            }
        }

        let mut lexer = Lexer {
            language: self.language,
            line,
            position: 0,
            spans: Vec::new(),
            command: true,
        };

        self.state = lexer.run(self.state);

        let mut spans = lexer.spans;
        fill(&mut spans, line.len());
        spans
    }
}

/// Highlights every line of `code` (split on `\n`).
pub fn highlight(language: Language, code: &str) -> Vec<Vec<(Range<usize>, Token)>> {
    let mut highlighter = Highlighter::new(language);

    code.split('\n')
        .map(|line| highlighter.line(line))
        .collect()
}

/// The color of a [`Token`]: the colors of `github-light` or
/// `github-dark-default`, depending on the theme, and the foreground of the
/// theme for plain text.
pub fn color(theme: &Theme, token: Token) -> Color {
    let t = tokens(theme);

    let (light, dark) = match token {
        Token::Plain => return t.palette.foreground,
        Token::Keyword => (0xd73a49, 0xff7b72),
        Token::String => (0x032f62, 0xa5d6ff),
        Token::Number | Token::Constant | Token::Property => (0x005cc5, 0x79c0ff),
        Token::Comment => (0x6a737d, 0x8b949e),
        Token::Function | Token::Type => (0x6f42c1, 0xd2a8ff),
        Token::Variable => (0xe36209, 0xffa657),
    };

    let rgb = if t.is_dark() { dark } else { light };

    Color::from_rgb8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

/// The last word of `code`, if it ends with one (and spaces).
fn previous_word(code: &str) -> Option<&str> {
    let code = code.trim_end();
    let start = code
        .char_indices()
        .rfind(|(_, c)| !(c.is_alphanumeric() || *c == '_'))
        .map_or(0, |(i, c)| i + c.len_utf8());

    (start < code.len()).then(|| &code[start..])
}

/// Fills the gaps between `spans` with [`Token::Plain`] and merges the
/// neighbors of the same kind.
fn fill(spans: &mut Vec<(Range<usize>, Token)>, len: usize) {
    let mut filled: Vec<(Range<usize>, Token)> = Vec::with_capacity(spans.len() * 2 + 1);
    let mut push = |range: Range<usize>, token: Token| {
        if range.is_empty() {
            return;
        }

        match filled.last_mut() {
            Some((last, kind)) if *kind == token && last.end == range.start => {
                last.end = range.end;
            }
            _ => filled.push((range, token)),
        }
    };

    let mut position = 0;

    for (range, token) in spans.drain(..) {
        push(position..range.start, Token::Plain);
        position = range.end;
        push(range, token);
    }

    push(position..len, Token::Plain);

    *spans = filled;
}

/// Whether `code` starts with three `quote`s.
fn triple_at(code: &str, quote: char) -> bool {
    let mut chars = code.chars();

    (0..3).all(|_| chars.next() == Some(quote))
}

struct Lexer<'a> {
    language: Language,
    line: &'a str,
    position: usize,
    spans: Vec<(Range<usize>, Token)>,
    /// Whether the next shell word is a command.
    command: bool,
}

impl<'a> Lexer<'a> {
    fn rest(&self) -> &'a str {
        &self.line[self.position..]
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn push(&mut self, start: usize, token: Token) {
        if self.position > start {
            self.spans.push((start..self.position, token));
        }
    }

    fn run(&mut self, state: State) -> State {
        match state {
            State::Code => {}
            State::BlockComment(depth) => {
                let depth = self.block_comment(0, depth);
                if depth > 0 {
                    return State::BlockComment(depth);
                }
            }
            State::RawString(hashes) => {
                if !self.raw_string_body(0, hashes) {
                    return state;
                }
            }
            State::String { quote, triple } => {
                if !self.string_body(0, quote, triple) {
                    return state;
                }
            }
        }

        while let Some(c) = self.peek() {
            let start = self.position;

            if c.is_whitespace() {
                self.position += c.len_utf8();
                continue;
            }

            if self
                .language
                .line_comment()
                .iter()
                .any(|comment| self.rest().starts_with(comment))
                && self.comment_allowed()
            {
                self.position = self.line.len();
                self.push(start, Token::Comment);
                break;
            }

            if self.language.block_comments() && self.rest().starts_with("/*") {
                self.position += 2;
                let depth = self.block_comment(start, 1);
                if depth > 0 {
                    return State::BlockComment(depth);
                }
                continue;
            }

            if let Some((prefix, hashes)) = self.raw_string_start() {
                self.position += prefix + hashes as usize + 1;
                if !self.raw_string_body(start, hashes) {
                    return State::RawString(hashes);
                }
                self.command = false;
                continue;
            }

            if self.language.quotes().contains(&c) && !self.is_lifetime(c) {
                let triple = self.language == Language::Toml && self.starts_with_triple(c);
                self.position += if triple { 3 } else { 1 };

                if !self.string_body(start, c, triple) {
                    return State::String { quote: c, triple };
                }

                if self.language == Language::Json
                    && self.followed_by(':')
                    && let Some(last) = self.spans.last_mut()
                {
                    last.1 = Token::Property;
                }
                self.command = false;
                continue;
            }

            match self.language {
                Language::Shell => self.shell(c, start),
                Language::Toml => self.toml(c, start),
                _ => self.code(c, start),
            }
        }

        State::Code
    }

    /// Whether a comment may start here: in a shell, `#` only starts a
    /// comment at the start of a word.
    fn comment_allowed(&self) -> bool {
        match self.language {
            Language::Shell => self.line[..self.position].chars().last().is_none_or(|c| {
                c.is_whitespace() || matches!(c, ';' | '|' | '&' | '(' | ')' | '<' | '>')
            }),
            _ => true,
        }
    }

    /// Whether a `'` starts a Rust lifetime (`'a`) rather than a character.
    fn is_lifetime(&self, c: char) -> bool {
        if self.language != Language::Rust || c != '\'' {
            return false;
        }

        let mut chars = self.rest().chars().skip(1);

        !matches!(
            (chars.next(), chars.next()),
            (Some('\\'), _) | (Some(_), Some('\''))
        )
    }

    /// Consumes a block comment, which is `depth` levels deep, returning the
    /// depth at the end of the line (`0` if it closed). Only Rust comments
    /// nest.
    fn block_comment(&mut self, start: usize, mut depth: u32) -> u32 {
        let nests = self.language == Language::Rust;

        while depth > 0 {
            let rest = self.rest();
            let close = rest.find("*/");
            let open = if nests { rest.find("/*") } else { None };

            match (open, close) {
                (Some(open), Some(close)) if open < close => {
                    depth += 1;
                    self.position += open + 2;
                }
                (_, Some(close)) => {
                    depth -= 1;
                    self.position += close + 2;
                }
                (Some(open), None) => {
                    depth += 1;
                    self.position += open + 2;
                }
                (None, None) => {
                    self.position = self.line.len();
                    break;
                }
            }
        }

        self.push(start, Token::Comment);
        depth
    }

    /// If a Rust raw string (`r"`, `r#"`, `br"`, `cr##"`...) starts here,
    /// the length of its prefix and its number of `#`.
    fn raw_string_start(&self) -> Option<(usize, u32)> {
        if self.language != Language::Rust {
            return None;
        }

        if self.line[..self.position]
            .chars()
            .last()
            .is_some_and(|c| c.is_alphanumeric() || c == '_')
        {
            return None;
        }

        let rest = self.rest();
        let prefix = if rest.starts_with("br") || rest.starts_with("cr") {
            2
        } else if rest.starts_with('r') {
            1
        } else {
            return None;
        };

        let after = &rest[prefix..];
        let hashes = after.bytes().take_while(|b| *b == b'#').count();

        after[hashes..]
            .starts_with('"')
            .then_some((prefix, hashes as u32))
    }

    /// Consumes a raw string up to its closing `"` and `hashes` `#`,
    /// returning whether it closes on this line.
    fn raw_string_body(&mut self, start: usize, hashes: u32) -> bool {
        let rest = self.rest();
        let closing = format!("\"{}", "#".repeat(hashes as usize));

        match rest.find(&closing) {
            Some(end) => {
                self.position += end + closing.len();
                self.push(start, Token::String);
                true
            }
            None => {
                self.position = self.line.len();
                self.push(start, Token::String);
                false
            }
        }
    }

    /// Consumes a string up to its closing quote, returning whether it
    /// closes on this line.
    fn string_body(&mut self, start: usize, quote: char, triple: bool) -> bool {
        let escapes = self.language.escapes(quote);
        // The quotes are all ASCII: the closing one is that many bytes.
        let closing = if triple { 3 } else { 1 };
        let rest = self.rest();
        let mut chars = rest.char_indices();

        while let Some((offset, c)) = chars.next() {
            if escapes && c == '\\' {
                let _ = chars.next();
                continue;
            }

            if c == quote && (!triple || triple_at(&rest[offset..], quote)) {
                // A multi-line TOML string may end with one or two quotes
                // of its own before the three closing ones (`"""a""""`):
                // the closing quotes are the last three.
                let extra = if triple {
                    rest[offset + closing..]
                        .chars()
                        .take_while(|&c| c == quote)
                        .take(2)
                        .count()
                } else {
                    0
                };
                self.position += offset + closing + extra;
                self.push(start, Token::String);
                return true;
            }
        }

        self.position = self.line.len();
        self.push(start, Token::String);

        // A string that cannot span lines ends with the line.
        !self.language.multiline(quote, triple)
    }

    /// Whether the next character that is not a space is `c`.
    fn followed_by(&self, c: char) -> bool {
        self.rest().trim_start().starts_with(c)
    }

    /// Whether the rest of the line starts with three `quote`s.
    fn starts_with_triple(&self, quote: char) -> bool {
        triple_at(self.rest(), quote)
    }

    fn word(&mut self, extra: &[char]) -> &'a str {
        let start = self.position;

        while let Some(c) = self.peek() {
            if c.is_alphanumeric() || c == '_' || extra.contains(&c) {
                self.position += c.len_utf8();
            } else {
                break;
            }
        }

        &self.line[start..self.position]
    }

    fn number(&mut self, start: usize) {
        while let Some(c) = self.peek() {
            if c.is_alphanumeric() || c == '_' || c == '.' && self.after_dot_is_digit() {
                self.position += c.len_utf8();
            } else if matches!(c, '+' | '-') && self.is_exponent(start) {
                self.position += 1;
            } else {
                break;
            }
        }

        self.push(start, Token::Number);
    }

    /// Whether the sign at the current position belongs to the exponent of
    /// the decimal number that starts at `start` (`1e-5`, not `0x1e-5`).
    fn is_exponent(&self, start: usize) -> bool {
        let Some(mantissa) = self.line[start..self.position].strip_suffix(['e', 'E']) else {
            return false;
        };

        mantissa.starts_with(|c: char| c.is_ascii_digit())
            && mantissa
                .chars()
                .all(|c| c.is_ascii_digit() || matches!(c, '_' | '.'))
            && self.rest()[1..].starts_with(|c: char| c.is_ascii_digit())
    }

    fn after_dot_is_digit(&self) -> bool {
        self.rest()[1..]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_digit())
    }

    /// Rust, JavaScript and JSON.
    fn code(&mut self, c: char, start: usize) {
        if c.is_ascii_digit() {
            self.number(start);
            return;
        }

        if c.is_alphabetic() || c == '_' || c == '$' && self.language == Language::JavaScript {
            let extra: &[char] = if self.language == Language::JavaScript {
                &['$']
            } else {
                &[]
            };
            let word = self.word(extra);
            let language = self.language;

            let token = if language.keywords().contains(&word) {
                Token::Keyword
            } else if language.constants().contains(&word) {
                Token::Constant
            } else if language.types().contains(&word) {
                Token::Type
            } else if language == Language::Rust
                && self.rest().starts_with('!')
                && !self.rest().starts_with("!=")
            {
                // A macro.
                self.position += 1;
                Token::Function
            } else if self.rest().starts_with('(')
                || language == Language::Rust && self.rest().starts_with("::<")
                || previous_word(&self.line[..start]) == Some("fn")
            {
                Token::Function
            } else if word.starts_with(|c: char| c.is_uppercase()) {
                Token::Type
            } else if language == Language::JavaScript && self.followed_by(':') && self.in_object()
            {
                Token::Property
            } else {
                Token::Plain
            };

            self.push(start, token);
            return;
        }

        self.position += c.len_utf8();
    }

    /// Whether the code before the current word looks like the inside of an
    /// object literal or a type (`{ key: ...` or `, key: ...`).
    fn in_object(&self) -> bool {
        let before = self.line[..self.position]
            .trim_end_matches(|c: char| c.is_alphanumeric() || c == '_' || c == '$')
            .trim_end();

        if before.ends_with(',') {
            // Parameters of a function are not properties.
            let mut open = Vec::new();

            for c in before.chars() {
                match c {
                    '(' | '{' | '[' => open.push(c),
                    ')' | '}' | ']' => {
                        let _ = open.pop();
                    }
                    _ => {}
                }
            }

            return open.last() != Some(&'(');
        }

        before.is_empty() || before.ends_with('{')
    }

    fn toml(&mut self, c: char, start: usize) {
        let first = self.line[..start].trim().is_empty();

        if c == '[' && first && self.is_table_header() {
            // A table header, `[package]` or `[[bin]]`.
            self.position += self.table_header_len();
            self.push(start, Token::Type);
            return;
        }

        if c.is_ascii_digit() || (c == '+' || c == '-') && self.after_dot_is_digit() {
            self.position += c.len_utf8();
            while let Some(c) = self.peek() {
                if c.is_alphanumeric() || matches!(c, '_' | '.' | '-' | ':' | '+') {
                    self.position += c.len_utf8();
                } else {
                    break;
                }
            }
            self.push(start, Token::Number);
            return;
        }

        if c.is_alphabetic() || c == '_' {
            let word = self.word(&['-', '.']);

            let token = if self.followed_by('=') && !self.after_equals(start) {
                Token::Property
            } else if Language::Toml.constants().contains(&word) {
                Token::Constant
            } else {
                Token::Plain
            };

            self.push(start, token);
            return;
        }

        self.position += c.len_utf8();
    }

    /// The length of the table header at the start of the rest of the line:
    /// up to its closing `]` (or `]]`), outside quotes.
    fn table_header_len(&self) -> usize {
        let rest = self.rest();
        let mut open = rest.chars().take_while(|&c| c == '[').count().min(2);
        let mut quote = None;
        let mut chars = rest.char_indices().skip(open);

        while let Some((i, c)) = chars.next() {
            match (quote, c) {
                (Some('"'), '\\') => {
                    let _ = chars.next();
                }
                (Some(q), c) if c == q => quote = None,
                (Some(_), _) => {}
                (None, '"' | '\'') => quote = Some(c),
                (None, ']') => {
                    open -= 1;
                    if open == 0 {
                        return i + 1;
                    }
                }
                _ => {}
            }
        }

        rest.len()
    }

    /// Whether the rest of the line is a table header (`[a."b"]`) rather
    /// than an array in a multi-line array: it has no `,` outside quotes.
    fn is_table_header(&self) -> bool {
        let mut quote = None;
        let mut chars = self.rest().chars();

        while let Some(c) = chars.next() {
            match (quote, c) {
                (Some('"'), '\\') => {
                    let _ = chars.next();
                }
                (Some(q), c) if c == q => quote = None,
                (Some(_), _) => {}
                (None, '"' | '\'') => quote = Some(c),
                (None, ',') => return false,
                (None, '#') => break,
                _ => {}
            }
        }

        true
    }

    /// Whether an `=` comes before `position` on the line (outside of
    /// strings, roughly), i.e. whether a word is part of a value.
    fn after_equals(&self, position: usize) -> bool {
        let before = &self.line[..position];
        let in_braces = before.rfind('{').is_some_and(|open| {
            before[open..].rfind([',', '{']).is_some_and(|last| {
                before[open + last..]
                    .trim_start_matches([',', '{'])
                    .trim()
                    .is_empty()
            })
        });

        before.contains('=') && !in_braces
    }

    fn shell(&mut self, c: char, start: usize) {
        // The prompt of a terminal session, `$ pnpm build`.
        if c == '$'
            && self.line[..start].trim().is_empty()
            && self.rest()[1..].starts_with(char::is_whitespace)
        {
            self.position += 1;
            self.command = true;
            return;
        }

        if c == '$' {
            self.position += 1;

            if self.rest().starts_with('{') {
                self.position = self
                    .rest()
                    .find('}')
                    .map_or(self.line.len(), |end| self.position + end + 1);
            } else if self.rest().starts_with('(') {
                // A command substitution: what follows is a command.
                self.position += 1;
                self.command = true;
                self.push(start, Token::Plain);
                return;
            } else {
                let _ = self.word(&[]);
            }

            self.push(start, Token::Variable);
            self.command = false;
            return;
        }

        if matches!(c, '|' | '&' | ';' | '(' | '`') {
            self.position += c.len_utf8();
            self.command = true;
            return;
        }

        if matches!(c, ')' | '<' | '>' | '{' | '}') {
            self.position += c.len_utf8();
            return;
        }

        // A word: everything up to a space or an operator.
        while let Some(c) = self.peek() {
            if c == '\\' {
                // A backslash escapes the next character.
                self.position += 1;
                if let Some(next) = self.peek() {
                    self.position += next.len_utf8();
                }
                continue;
            }

            if c.is_whitespace()
                || matches!(
                    c,
                    '|' | '&' | ';' | '(' | ')' | '<' | '>' | '"' | '\'' | '`' | '$'
                )
            {
                break;
            }
            self.position += c.len_utf8();
        }

        let word = &self.line[start..self.position];

        let token = if !self.command {
            Token::Plain
        } else if Language::Shell.keywords().contains(&word) {
            // `then`, `do`... are followed by a command.
            self.command = !matches!(
                word,
                "export" | "local" | "for" | "case" | "in" | "function"
            );
            self.push(start, Token::Keyword);
            return;
        } else if let Some(equals) = word.find('=') {
            // An assignment, `NAME=value`, before an optional command.
            self.spans.push((start..start + equals, Token::Variable));
            return;
        } else if word == "sudo" || word == "env" {
            self.push(start, Token::Function);
            return;
        } else {
            self.command = false;
            Token::Function
        };

        self.push(start, token);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tokens(language: Language, code: &str) -> Vec<Vec<(String, Token)>> {
        highlight(language, code)
            .into_iter()
            .zip(code.split('\n'))
            .map(|(spans, line)| {
                spans
                    .into_iter()
                    .filter(|(_, token)| *token != Token::Plain)
                    .map(|(range, token)| (line[range].to_owned(), token))
                    .collect()
            })
            .collect()
    }

    fn of(pairs: &[(&str, Token)]) -> Vec<(String, Token)> {
        pairs.iter().map(|(s, t)| ((*s).to_owned(), *t)).collect()
    }

    #[test]
    fn spans_cover_every_line() {
        let code = "fn main() {\n    println!(\"héllo\"); // done\n}";

        for (spans, line) in highlight(Language::Rust, code).iter().zip(code.split('\n')) {
            let mut end = 0;
            for (range, _) in spans {
                assert_eq!(range.start, end);
                end = range.end;
            }
            assert_eq!(end, line.len());
        }
    }

    #[test]
    fn rust() {
        use Token::*;

        let lines = tokens(
            Language::Rust,
            "use iced::Element;\n/* a\n b */ fn view<'a>(x: u32) -> Option<&'a str> {\n    let c = 'x';\n    println!(\"{x}\") // print\n}",
        );

        assert_eq!(lines[0], of(&[("use", Keyword), ("Element", Type)]));
        assert_eq!(lines[1], of(&[("/* a", Comment)]));
        assert_eq!(
            lines[2],
            of(&[
                (" b */", Comment),
                ("fn", Keyword),
                ("view", Function),
                ("u32", Type),
                ("Option", Type),
                ("str", Type),
            ])
        );
        assert_eq!(lines[3], of(&[("let", Keyword), ("'x'", String)]));
        assert_eq!(
            lines[4],
            of(&[
                ("println!", Function),
                ("\"{x}\"", String),
                ("// print", Comment)
            ])
        );
    }

    #[test]
    fn rust_raw_strings() {
        use Token::*;

        let lines = tokens(Language::Rust, "let p = r\"C:\\\";\nlet q = 1;");
        assert_eq!(lines[0], of(&[("let", Keyword), ("r\"C:\\\"", String)]));
        assert_eq!(lines[1], of(&[("let", Keyword), ("1", Number)]));

        let lines = tokens(Language::Rust, "r#\"a\\\"# x\nr#\" \" \"# y\nbr\"z\" 2");
        assert_eq!(lines[0], of(&[("r#\"a\\\"#", String)]));
        assert_eq!(lines[1], of(&[("r#\" \" \"#", String)]));
        assert_eq!(lines[2], of(&[("br\"z\"", String), ("2", Number)]));

        let lines = tokens(Language::Rust, "r##\"a\n\"# b\"## 1\n2");
        assert_eq!(lines[0], of(&[("r##\"a", String)]));
        assert_eq!(lines[1], of(&[("\"# b\"##", String), ("1", Number)]));
        assert_eq!(lines[2], of(&[("2", Number)]));

        // Not a raw string.
        let lines = tokens(Language::Rust, "bar\"x\" r");
        assert_eq!(lines[0], of(&[("\"x\"", String)]));
    }

    #[test]
    fn rust_nested_comments() {
        use Token::*;

        let lines = tokens(Language::Rust, "/* a /* b */ c */ 1\n/* /*\n*/ 2\n*/ 3");
        assert_eq!(
            lines[0],
            of(&[("/* a /* b */ c */", Comment), ("1", Number)])
        );
        assert_eq!(lines[1], of(&[("/* /*", Comment)]));
        assert_eq!(lines[2], of(&[("*/ 2", Comment)]));
        assert_eq!(lines[3], of(&[("*/", Comment), ("3", Number)]));
    }

    #[test]
    fn rust_not_equal_is_not_a_macro() {
        use Token::*;

        let lines = tokens(Language::Rust, "x!= y; vec![1]");
        assert_eq!(lines[0], of(&[("vec!", Function), ("1", Number)]));
    }

    #[test]
    fn shell_backslash_escapes_quotes() {
        use Token::*;

        let lines = tokens(Language::Shell, "echo \\'hi\necho 2");
        assert_eq!(lines[0], of(&[("echo", Function)]));
        assert_eq!(lines[1], of(&[("echo", Function)]));
    }

    #[test]
    fn toml_table_header_ends_at_first_bracket() {
        use Token::*;

        let lines = tokens(
            Language::Toml,
            "[package] # see [docs]\n[[bin]] # [x]\n[\"a]b\"] # c",
        );
        assert_eq!(
            lines[0],
            of(&[("[package]", Type), ("# see [docs]", Comment)])
        );
        assert_eq!(lines[1], of(&[("[[bin]]", Type), ("# [x]", Comment)]));
        assert_eq!(lines[2], of(&[("[\"a]b\"]", Type), ("# c", Comment)]));
    }

    #[test]
    fn number_exponent_sign() {
        use Token::*;

        let lines = tokens(Language::JavaScript, "a = 1e-5 + 1.5e+3 - 2E-10");
        assert_eq!(
            lines[0],
            of(&[("1e-5", Number), ("1.5e+3", Number), ("2E-10", Number)])
        );
        // The sign after a hex digit is an operator.
        let lines = tokens(Language::Rust, "0x1e-5");
        assert_eq!(lines[0], of(&[("0x1e", Number), ("5", Number)]));
    }

    #[test]
    fn shell_comment_after_operator() {
        use Token::*;

        let lines = tokens(Language::Shell, "echo a;# note\nls|#x\necho a#b");
        assert_eq!(lines[0], of(&[("echo", Function), ("# note", Comment)]));
        assert_eq!(lines[1], of(&[("ls", Function), ("#x", Comment)]));
        assert_eq!(lines[2], of(&[("echo", Function)]));
    }

    #[test]
    fn shell_session_output_does_not_leak_strings() {
        use Token::*;

        // Output before the first prompt.
        let lines = tokens(Language::Shell, "Can't connect\n$ cargo run\n$ cargo run");
        assert_eq!(lines[1], of(&[("cargo", Function)]));
        assert_eq!(lines[2], of(&[("cargo", Function)]));

        // An unmatched quote in a command does not reach the output.
        let lines = tokens(Language::Shell, "$ echo 'a\nout\n$ cargo run");
        assert_eq!(lines[1], of(&[]));
        assert_eq!(lines[2], of(&[("cargo", Function)]));

        // In a script, a quote still spans lines.
        let lines = tokens(Language::Shell, "echo 'a\nb'\necho 2");
        assert_eq!(lines[1], of(&[("b'", String)]));
    }

    #[test]
    fn javascript_parameters_are_not_properties() {
        use Token::*;

        let lines = tokens(Language::JavaScript, "function f(a, b: number) {}");
        assert_eq!(
            lines[0],
            of(&[("function", Keyword), ("f", Function), ("number", Type)])
        );
        let lines = tokens(Language::JavaScript, "f({ a: 1, b: 2 })");
        assert_eq!(
            lines[0],
            of(&[
                ("f", Function),
                ("a", Property),
                ("1", Number),
                ("b", Property),
                ("2", Number)
            ])
        );
    }

    #[test]
    fn backslashes_escape_only_where_the_language_says() {
        use Token::*;

        // A backslash escapes in Rust strings, and in the basic strings of
        // TOML, not in its literal strings or in single quotes in a shell.
        let rust = tokens(Language::Rust, "let s = \"a\\\"b\"; x");
        assert_eq!(rust[0], of(&[("let", Keyword), ("\"a\\\"b\"", String)]));
        let toml = tokens(Language::Toml, "a = 'C:\\' # path\nb = \"\\\"\" # quote");
        assert_eq!(
            toml[0],
            of(&[("a", Property), ("'C:\\'", String), ("# path", Comment)])
        );
        assert_eq!(
            toml[1],
            of(&[("b", Property), ("\"\\\"\"", String), ("# quote", Comment)])
        );
        let shell = tokens(Language::Shell, "echo 'a\\' # b");
        assert_eq!(
            shell[0],
            of(&[("echo", Function), ("'a\\'", String), ("# b", Comment)])
        );
    }

    #[test]
    fn only_some_strings_span_lines() {
        use Token::*;

        // A JSON string ends with its line, a Rust string does not.
        let json = tokens(Language::Json, "\"a\n1");
        assert_eq!(json[1], of(&[("1", Number)]));
        let rust = tokens(Language::Rust, "\"a\n1\"");
        assert_eq!(rust[1], of(&[("1\"", String)]));
        // Nor does a JavaScript template, unlike its other strings.
        let js = tokens(Language::JavaScript, "`a\n1`\n'b\n2");
        assert_eq!(js[1], of(&[("1`", String)]));
        assert_eq!(js[3], of(&[("2", Number)]));
    }

    #[test]
    fn a_shell_comment_starts_a_word() {
        use Token::*;

        let lines = tokens(Language::Shell, "echo a#b\necho a;# c");
        assert_eq!(lines[0], of(&[("echo", Function)]));
        assert_eq!(lines[1], of(&[("echo", Function), ("# c", Comment)]));
    }

    #[test]
    fn a_dot_after_a_number_is_a_method() {
        use Token::*;

        let lines = tokens(Language::Rust, "1.max(2) 1.5");
        assert_eq!(
            lines[0],
            of(&[
                ("1", Number),
                ("max", Function),
                ("2", Number),
                ("1.5", Number)
            ])
        );
    }

    #[test]
    fn toml_multiline_strings_may_end_with_their_own_quotes() {
        use Token::*;

        let lines = tokens(
            Language::Toml,
            "a = \"\"\"x\"\"\"\"\" # one\nb = '''y''''  # two\nc = \"\"\"\nz\"\"\"\" # three",
        );
        assert_eq!(
            lines[0],
            of(&[
                ("a", Property),
                ("\"\"\"x\"\"\"\"\"", String),
                ("# one", Comment)
            ])
        );
        assert_eq!(
            lines[1],
            of(&[("b", Property), ("'''y''''", String), ("# two", Comment)])
        );
        assert_eq!(lines[3], of(&[("z\"\"\"\"", String), ("# three", Comment)]));
    }

    #[test]
    fn toml_array_lines_are_not_tables() {
        use Token::*;

        let lines = tokens(
            Language::Toml,
            "a = [\n    [\"a\", \"b\"],\n    [1, 2],\n]\n  [[bin]]\n[a.\"b c\"]",
        );
        assert_eq!(lines[1], of(&[("\"a\"", String), ("\"b\"", String)]));
        assert_eq!(lines[2], of(&[("1", Number), ("2", Number)]));
        assert_eq!(lines[4], of(&[("[[bin]]", Type)]));
        assert_eq!(lines[5], of(&[("[a.\"b c\"]", Type)]));
    }

    #[test]
    fn toml() {
        use Token::*;

        let lines = tokens(
            Language::Toml,
            "[dependencies]\niced = { version = \"0.14\", features = [\"svg\"] }\nedition = 2024 # comment\nflag = true",
        );

        assert_eq!(lines[0], of(&[("[dependencies]", Type)]));
        assert_eq!(
            lines[1],
            of(&[
                ("iced", Property),
                ("version", Property),
                ("\"0.14\"", String),
                ("features", Property),
                ("\"svg\"", String),
            ])
        );
        assert_eq!(
            lines[2],
            of(&[
                ("edition", Property),
                ("2024", Number),
                ("# comment", Comment)
            ])
        );
        assert_eq!(lines[3], of(&[("flag", Property), ("true", Constant)]));
    }

    #[test]
    fn shell() {
        use Token::*;

        let lines = tokens(
            Language::Shell,
            "pnpm add ai # install\nFOO=1 cargo run -p gallery | grep \"$HOME\"\nif true; then echo $PATH; fi",
        );

        assert_eq!(lines[0], of(&[("pnpm", Function), ("# install", Comment)]));
        assert_eq!(
            tokens(
                Language::Shell,
                "$ pnpm build
> next build
Done in 2s"
            ),
            vec![of(&[("pnpm", Function)]), vec![], vec![]]
        );
        assert_eq!(
            lines[1],
            of(&[
                ("FOO", Variable),
                ("cargo", Function),
                ("grep", Function),
                ("\"$HOME\"", String),
            ])
        );
        assert_eq!(
            lines[2],
            of(&[
                ("if", Keyword),
                ("true", Function),
                ("then", Keyword),
                ("echo", Function),
                ("$PATH", Variable),
                ("fi", Keyword),
            ])
        );
    }

    #[test]
    fn javascript() {
        use Token::*;

        let lines = tokens(
            Language::JavaScript,
            "import { Button } from \"@/ui\"\nconst config = { name: `a\nb`, size: 2 }\nexport function App(): string {}",
        );

        assert_eq!(
            lines[0],
            of(&[
                ("import", Keyword),
                ("Button", Type),
                ("from", Keyword),
                ("\"@/ui\"", String)
            ])
        );
        assert_eq!(
            lines[1],
            of(&[("const", Keyword), ("name", Property), ("`a", String)])
        );
        assert_eq!(
            lines[2],
            of(&[("b`", String), ("size", Property), ("2", Number)])
        );
        assert_eq!(
            lines[3],
            of(&[
                ("export", Keyword),
                ("function", Keyword),
                ("App", Function),
                ("string", Type)
            ])
        );
    }

    #[test]
    fn json() {
        use Token::*;

        let lines = tokens(
            Language::Json,
            "{ \"name\": \"ui\", \"private\": true, \"n\": 1.5 }",
        );

        assert_eq!(
            lines[0],
            of(&[
                ("\"name\"", Property),
                ("\"ui\"", String),
                ("\"private\"", Property),
                ("true", Constant),
                ("\"n\"", Property),
                ("1.5", Number),
            ])
        );
    }

    #[test]
    fn languages_by_name() {
        assert_eq!(Language::from_name("RS"), Some(Language::Rust));
        assert_eq!(Language::from_name("tsx"), Some(Language::JavaScript));
        assert_eq!(Language::from_name("bash"), Some(Language::Shell));
        assert_eq!(Language::from_name("cobol"), None);
    }
}
