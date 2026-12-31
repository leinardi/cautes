// Copyright 2026 Roberto Leinardi.
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

//! Translations: `po/POTFILES.in` lists exactly the files with translatable strings, the
//! translatable Rust sources keep each string on one line, and xgettext, with the keywords of
//! `po/meson.build`, extracts every string they pass to a gettext function.
//!
//! A file with translatable strings that is not listed is never extracted, so its strings are never
//! translated; a listed file that does not exist breaks the `cautes-pot` target. The `.pot` is
//! extracted from Rust as C (Meson's `glib` preset), and C keeps the indentation after a `\`
//! line continuation that Rust drops, so such a string's msgid never matches the text the app looks
//! up. The continuation rule covers every Rust source under `src/`, listed or not, so a file that
//! gains its first translatable string is already clean.
//!
//! `src/i18n.rs` is the one door to gettext: nothing else but `src/main.rs`, which sets it up, names
//! `gettextrs`. xgettext reads literals only, so every message, plural and context is a literal at
//! the call, and a gettext function is never used as a value: a message that reaches it through a
//! closure would silently stay in English.

use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::LazyLock;

use meta::repo;
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use regex::Regex;
use repo_meta::flatpak::string_continuation_problems;
use repo_meta::report;

const POTFILES: &str = "po/POTFILES.in";

fn regex(pattern: &str) -> Regex {
    Regex::new(pattern).unwrap_or_else(|error| panic!("invalid pattern {pattern}: {error}"))
}

/// A translatable string in Blueprint: `_("...")` or `C_("context", "...")`.
static BLUEPRINT_STRING: LazyLock<Regex> = LazyLock::new(|| regex(r#"\b(C_|_)\(\s*""#));
/// A gettext call in Rust.
static RUST_STRING: LazyLock<Regex> =
    LazyLock::new(|| regex(r"\b(gettext|pgettext|ngettext|npgettext|gettext_f|ngettext_f)\s*\("));

/// The files `POTFILES.in` lists, comments and blank lines left out.
fn listed(potfiles: &str) -> Vec<String> {
    potfiles
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

/// Whether a source file holds a translatable string. The desktop file, the schema and the
/// metainfo templates always do: their names, summaries and descriptions are merged per language.
fn translatable(path: &str, content: &str) -> bool {
    if has_extension(path, "blp") {
        BLUEPRINT_STRING.is_match(content)
    } else if has_extension(path, "rs") {
        RUST_STRING.is_match(content)
    } else {
        // A D-Bus service file names the binary and nothing a user reads.
        path.starts_with("data/") && has_extension(path, "in") && !path.ends_with(".service.in")
    }
}

/// Whether the file name at `path` ends in the extension `extension`, as written.
fn has_extension(path: &str, extension: &str) -> bool {
    Path::new(path)
        .extension()
        .is_some_and(|found| found == extension)
}

/// What is wrong with `POTFILES.in` given the candidate sources and their contents: a file with
/// strings that is not listed, a listed file that is not a candidate, and a list out of order.
fn potfiles_problems(potfiles: &str, sources: &[(String, String)]) -> Vec<String> {
    let listed = listed(potfiles);
    let mut problems: Vec<String> = sources
        .iter()
        .filter(|(path, content)| translatable(path, content) && !listed.contains(path))
        .map(|(path, _)| format!("{path} has translatable strings but is not in {POTFILES}"))
        .collect();
    problems.extend(
        listed
            .iter()
            .filter(|path| !sources.iter().any(|(source, _)| source == *path))
            .map(|path| format!("{POTFILES} lists {path}, which is not a translatable source")),
    );
    let mut sorted = listed.clone();
    sorted.sort();
    if sorted != listed {
        problems.push(format!("{POTFILES} is not sorted"));
    }
    problems
}

/// The candidate sources of the repository: the Rust sources of the application, the Blueprint
/// templates and the data templates, with their contents.
fn candidate_sources() -> Vec<(String, String)> {
    let mut paths = repo().files_under("src", &[".rs"]);
    paths.extend(repo().files_under("data", &[".blp", ".in"]));
    paths
        .into_iter()
        .map(|path| {
            let content = repo().read(&path);
            (path, content)
        })
        .collect()
}

#[test]
fn potfiles_lists_exactly_the_translatable_sources() {
    let sources = candidate_sources();
    assert!(
        sources
            .iter()
            .any(|(path, content)| has_extension(path, "blp") && translatable(path, content)),
        "no Blueprint file with a translatable string found; the check would pass on nothing"
    );
    let problems = potfiles_problems(&repo().read(POTFILES), &sources);
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// The negative control: an unlisted file with strings, a listed file that does not exist and an
/// unsorted list are each refused; a file without strings need not be listed.
#[test]
fn potfiles_rules() {
    let sources = vec![
        (
            "data/a.desktop.in.in".to_owned(),
            "[Desktop Entry]\n".to_owned(),
        ),
        (
            "data/resources/ui/b.blp".to_owned(),
            "title: _(\"B\");\n".to_owned(),
        ),
        ("src/c.rs".to_owned(), "gettext(\"C\")\n".to_owned()),
        ("src/d.rs".to_owned(), "fn main() {}\n".to_owned()),
        (
            "data/e.service.in".to_owned(),
            "[D-BUS Service]\nName=@app-id@\n".to_owned(),
        ),
    ];
    let complete = "# sorted\ndata/a.desktop.in.in\ndata/resources/ui/b.blp\nsrc/c.rs\n";
    assert_eq!(potfiles_problems(complete, &sources), Vec::<String>::new());
    for (name, potfiles) in [
        (
            "a Rust file missing",
            "data/a.desktop.in.in\ndata/resources/ui/b.blp\n",
        ),
        (
            "a Blueprint file missing",
            "data/a.desktop.in.in\nsrc/c.rs\n",
        ),
        (
            "a data template missing",
            "data/resources/ui/b.blp\nsrc/c.rs\n",
        ),
        (
            "a file that does not exist",
            "data/a.desktop.in.in\ndata/resources/ui/b.blp\nsrc/c.rs\nsrc/gone.rs\n",
        ),
        (
            "unsorted",
            "src/c.rs\ndata/a.desktop.in.in\ndata/resources/ui/b.blp\n",
        ),
    ] {
        assert_eq!(
            potfiles_problems(potfiles, &sources).len(),
            1,
            "{name} was accepted"
        );
    }
}

#[test]
fn rust_sources_have_no_string_continuations() {
    let repo = repo();
    let sources = repo.read_all(&repo.files_under("src", &[".rs"]));
    assert!(
        !sources.is_empty(),
        "no Rust source under src/; the check would pass on nothing"
    );
    let problems = string_continuation_problems(&sources);
    assert!(problems.is_empty(), "{}", report(&problems));
}

/// The negative control: a real source with a string continued with `\` after it is refused at that
/// line, and an escaped backslash at a line's end is not.
#[test]
fn a_continued_string_is_refused() {
    let content = repo().read("src/main.rs");
    let lines = content.lines().count();
    let with = |end: &str| vec![("src/main.rs".to_owned(), format!("{content}{end}"))];
    let problems = string_continuation_problems(&with("const X: &str = \"it may \\\n    be\";\n"));
    assert!(
        problems.len() == 1 && report(&problems).contains(&(lines + 1).to_string()),
        "{}",
        report(&problems)
    );
    let escaped = string_continuation_problems(&with("// C:\\\\\n"));
    assert!(escaped.is_empty(), "{}", report(&escaped));
}

/// The keywords `po/meson.build` adds to the `glib` preset, as xgettext arguments.
fn meson_keywords() -> Vec<String> {
    let keyword = regex(r"'(--keyword=[^']+)'");
    keyword
        .captures_iter(&repo().read("po/meson.build"))
        .map(|captures| captures[1].to_owned())
        .collect()
}

/// The keywords of Meson's `glib` preset that the Rust sources use.
const GLIB_PRESET: [&str; 6] = [
    "--from-code=UTF-8",
    "--add-comments",
    "--keyword=_",
    "--keyword=N_",
    "--keyword=C_:1c,2",
    "--keyword=NC_:1c,2",
];

/// The catalogue xgettext extracts from `files` under `root` with `keywords`, the language chosen
/// by extension as for the `cautes-pot` target.
fn extract(root: &Path, files: &[String], keywords: &[String]) -> String {
    let output =
        tempfile::tempdir().unwrap_or_else(|error| panic!("a temporary directory: {error}"));
    let pot = output.path().join("messages.pot");
    let status = Command::new("xgettext")
        .args(GLIB_PRESET)
        .args(keywords)
        .arg("--directory")
        .arg(root)
        .arg("--output")
        .arg(&pot)
        .args(files)
        .stderr(Stdio::null())
        .status()
        .unwrap_or_else(|error| panic!("xgettext does not run (it comes with gettext): {error}"));
    assert!(status.success(), "xgettext failed: {status}");
    fs::read_to_string(&pot).unwrap_or_default()
}

/// A string of a catalogue or a source, its escapes resolved.
fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(character) = chars.next() {
        if character == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some(other) => out.push(other),
                None => {}
            }
        } else {
            out.push(character);
        }
    }
    out
}

/// What a line of a catalogue holds between its quotes; a quote of the message itself, at its end,
/// stays.
fn unquoted(line: &str) -> &str {
    let line = line.trim();
    line.strip_prefix('"')
        .and_then(|line| line.strip_suffix('"'))
        .unwrap_or(line)
}

/// Every context, message and plural of a catalogue.
fn catalogue_strings(pot: &str) -> HashSet<String> {
    let mut strings = HashSet::new();
    let mut current: Option<String> = None;
    for line in pot.lines() {
        let quoted = ["msgctxt ", "msgid_plural ", "msgid "]
            .iter()
            .find_map(|keyword| line.strip_prefix(keyword));
        if let Some(quoted) = quoted {
            strings.extend(current.take());
            current = Some(unescape(unquoted(quoted)));
        } else if let (Some(text), true) = (current.as_mut(), line.starts_with('"')) {
            text.push_str(&unescape(unquoted(line)));
        } else {
            strings.extend(current.take());
        }
    }
    strings.extend(current);
    strings.remove("");
    strings
}

/// The string literals a Rust source passes to the gettext functions: the context and the message
/// of `pgettext`, the singular and the plural of `ngettext` and `ngettext_f`, the message of the
/// others. A call whose first argument is not a literal gives none, and a call in a comment is
/// skipped.
fn source_strings(content: &str) -> Vec<String> {
    let call = regex(r"\b(gettext|gettext_f|pgettext|ngettext|ngettext_f)\(");
    let literal = regex(r#"^(?:\s|//[^\n]*\n)*"((?:[^"\\]|\\.)*)"\s*,?"#);
    let mut strings = Vec::new();
    for found in call.captures_iter(content) {
        let start = found.get(0).map_or(0, |whole| whole.start());
        let line_start = content[..start]
            .rfind('\n')
            .map_or(0, |newline| newline + 1);
        if content[line_start..start].contains("//") {
            // A comment, which xgettext does not read.
            continue;
        }
        let wanted = match &found[1] {
            "gettext" | "gettext_f" => 1,
            _ => 2,
        };
        let mut rest = &content[found.get(0).map_or(0, |whole| whole.end())..];
        for _ in 0..wanted {
            let Some(captures) = literal.captures(rest) else {
                break;
            };
            strings.push(unescape(&captures[1]));
            rest = &rest[captures.get(0).map_or(0, |whole| whole.end())..];
        }
    }
    strings
}

/// The keywords of `po/meson.build` extract both forms of the placeholder functions, and without
/// them xgettext would not.
#[test]
fn xgettext_extracts_the_placeholder_functions() {
    let sample = tempfile::tempdir().expect("a temporary directory");
    fs::write(
        sample.path().join("sample.rs"),
        "fn sample(count: u64) {\n    gettext_f(\"Sample {name}\", &[(\"name\", \"x\")]);\n    \
         ngettext_f(\"{n} sample\", \"{n} samples\", count, &[]);\n}\n",
    )
    .expect("the sample is written");
    let files = ["sample.rs".to_owned()];
    let keywords = meson_keywords();
    assert!(!keywords.is_empty(), "po/meson.build passes no keyword");
    let strings = catalogue_strings(&extract(sample.path(), &files, &keywords));
    for wanted in ["Sample {name}", "{n} sample", "{n} samples"] {
        assert!(
            strings.contains(wanted),
            "{wanted:?} not extracted: {strings:?}"
        );
    }
    let without = catalogue_strings(&extract(sample.path(), &files, &[]));
    assert!(
        !without.contains("{n} samples"),
        "the sample extracts without the keywords; the check proves nothing"
    );
}

/// Every string literal the listed Rust sources pass to a gettext function reaches the catalogue.
#[test]
fn every_rust_string_reaches_the_catalogue() {
    let rust: Vec<String> = listed(&repo().read(POTFILES))
        .into_iter()
        .filter(|path| has_extension(path, "rs"))
        .collect();
    let catalogue = catalogue_strings(&extract(repo().root(), &rust, &meson_keywords()));
    let mut checked = 0;
    let mut missing = Vec::new();
    for path in &rust {
        for string in source_strings(&repo().read(path)) {
            checked += 1;
            if !catalogue.contains(&string) {
                missing.push(format!("{path}: {string:?}"));
            }
        }
    }
    assert!(
        checked > 0,
        "no translatable Rust string found; the check would pass on nothing"
    );
    assert!(missing.is_empty(), "not extracted:\n{}", missing.join("\n"));
}

#[test]
fn source_strings_reads_literal_arguments_only() {
    let source = "gettext_f(\n    // Translators: a note.\n    \"A {b}\",\n    &[]);\n\
                  pgettext(\"ctx\", \"Mon\");\nngettext_f(\"{n} x\", \"{n} xs\", 2, &[]);\n\
                  fn gettext_f(msgid: &str) {}\n/// gettext_f(\"In a doc\")\ngettext(\"say \\\"hi\\\"\")";
    assert_eq!(
        source_strings(source),
        ["A {b}", "ctx", "Mon", "{n} x", "{n} xs", "say \"hi\""]
    );
}

/// The gettext functions of `src/i18n.rs`, and how many literals each takes first: the context, the
/// message and the plural.
const GETTEXT_FUNCTIONS: [(&str, usize); 5] = [
    ("gettext", 1),
    ("gettext_f", 1),
    ("ngettext", 2),
    ("ngettext_f", 2),
    ("pgettext", 2),
];
/// Where the gettext functions are defined, and may be handled as values.
const DOOR: &str = "src/i18n.rs";
/// Where the locale and the text domain are set up: the one other file that names `gettextrs`.
const SETUP: &str = "src/main.rs";
const NAMES_GETTEXTRS: &str = "names gettextrs, whose one door is src/i18n.rs";

/// Whether the first `wanted` arguments of a call are each one string literal.
fn starts_with_literals(arguments: TokenStream, wanted: usize) -> bool {
    let tokens: Vec<TokenTree> = arguments.into_iter().collect();
    let is_comma =
        |token: &TokenTree| matches!(token, TokenTree::Punct(punct) if punct.as_char() == ',');
    let literals = tokens
        .split(is_comma)
        .take(wanted)
        .filter(|argument| {
            matches!(argument, [TokenTree::Literal(literal)] if literal.to_string().starts_with('"'))
        })
        .count();
    literals == wanted
}

/// Every misuse of the gettext functions in `tokens`, as its line and what is wrong. A `use` of
/// them is fine, unless it renames one.
fn gettext_misuses(tokens: TokenStream, problems: &mut Vec<(usize, String)>) {
    let tokens: Vec<TokenTree> = tokens.into_iter().collect();
    for (index, token) in tokens.iter().enumerate() {
        if let TokenTree::Group(group) = token {
            gettext_misuses(group.stream(), problems);
            continue;
        }
        let TokenTree::Ident(ident) = token else {
            continue;
        };
        let name = ident.to_string();
        let line = ident.span().start().line;
        if name == "gettextrs" {
            problems.push((line, NAMES_GETTEXTRS.to_owned()));
        }
        let Some((_, wanted)) = GETTEXT_FUNCTIONS
            .iter()
            .find(|(function, _)| *function == name)
        else {
            continue;
        };
        match tokens.get(index + 1) {
            Some(TokenTree::Group(call)) if call.delimiter() == Delimiter::Parenthesis => {
                if !starts_with_literals(call.stream(), *wanted) {
                    problems.push((
                        line,
                        format!("{name} takes {wanted} string literal(s) first: xgettext reads nothing else"),
                    ));
                }
            }
            _ => problems.push((
                line,
                format!("{name} is used as a value: xgettext cannot see what it translates"),
            )),
        }
    }
}

/// `tokens` without the `use` declarations that only import, at every depth.
fn without_imports(tokens: TokenStream) -> TokenStream {
    let mut kept = Vec::new();
    let mut tokens = tokens.into_iter();
    while let Some(token) = tokens.next() {
        match token {
            TokenTree::Ident(ident) if ident == "use" => {
                let declaration: Vec<TokenTree> = tokens
                    .by_ref()
                    .take_while(
                        |token| !matches!(token, TokenTree::Punct(punct) if punct.as_char() == ';'),
                    )
                    .collect();
                let declaration: TokenStream = declaration.into_iter().collect();
                let text = declaration.to_string();
                let renames = GETTEXT_FUNCTIONS
                    .iter()
                    .any(|(name, _)| regex(&format!(r"\b{name} as\b")).is_match(&text));
                if renames || text.contains("gettextrs") {
                    kept.extend(declaration);
                }
            }
            TokenTree::Group(group) => {
                let mut inner =
                    proc_macro2::Group::new(group.delimiter(), without_imports(group.stream()));
                inner.set_span(group.span());
                kept.push(TokenTree::Group(inner));
            }
            other @ (TokenTree::Ident(_) | TokenTree::Punct(_) | TokenTree::Literal(_)) => {
                kept.push(other);
            }
        }
    }
    kept.into_iter().collect()
}

/// The misuses of the gettext functions in the source `content`, one line each.
fn gettext_problems(path: &str, content: &str) -> Vec<String> {
    let tokens: TokenStream = content
        .parse()
        .unwrap_or_else(|error| panic!("{path} is not Rust: {error}"));
    let mut problems = Vec::new();
    gettext_misuses(without_imports(tokens), &mut problems);
    problems
        .into_iter()
        .map(|(line, problem)| format!("{path}:{line}: {problem}"))
        .collect()
}

#[test]
fn messages_are_literals_and_go_through_one_door() {
    let sources: Vec<(String, String)> = candidate_sources()
        .into_iter()
        .filter(|(path, _)| has_extension(path, "rs") && path != DOOR)
        .collect();
    assert!(
        sources
            .iter()
            .any(|(_, content)| !source_strings(content).is_empty()),
        "no message found; the check would pass on nothing"
    );
    let problems: Vec<String> = sources
        .iter()
        .flat_map(|(path, content)| gettext_problems(path, content))
        .filter(|problem| !(problem.starts_with(SETUP) && problem.ends_with(NAMES_GETTEXTRS)))
        .collect();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// The negative control: a message through a closure, a variable, a function used as a value, a
/// rename and `gettextrs` itself are each refused; calls with literals, imports, comments and
/// strings are not.
#[test]
fn messages_that_are_not_literals_are_refused() {
    let clean = "use crate::i18n::{gettext, ngettext_f};\n\
                 /// `gettext(name)` in a comment.\n\
                 fn f(n: u64) -> String {\n    let _ = \"gettext(name)\";\n    \
                 // Translators: a note.\n    \
                 vec![gettext(\n        // Translators: a note.\n        \"One, two\",\n    )];\n    \
                 pgettext(\"context\", \"One\");\n    \
                 ngettext_f(\"{n} x\", \"{n} xs\", n, &[(\"n\", &n.to_string())])\n}\n";
    assert_eq!(gettext_problems("clean.rs", clean), Vec::<String>::new());
    for (name, bad) in [
        ("a variable", "fn f(name: &str) { gettext(name); }"),
        ("an expression", "fn f() { gettext(&format!(\"{x}\")); }"),
        (
            "a plural that is a variable",
            "fn f() { ngettext_f(\"{n} x\", many, 2, &[]); }",
        ),
        (
            "a message without its literal context",
            "fn f() { pgettext(CONTEXT, \"One\"); }",
        ),
        ("inside a macro", "fn f() { vec![gettext(name)]; }"),
        ("a value", "fn f() { let text = gettext; }"),
        ("a value in a call", "fn f() { names.map(gettext); }"),
        ("a renamed import", "use crate::i18n::gettext as text;"),
        ("gettextrs", "fn f() { gettextrs::textdomain(\"x\"); }"),
        ("an import of gettextrs", "use gettextrs::gettext;"),
        (
            "a closure",
            "fn f() { let count = |one: &str, many: &str| ngettext_f(one, many, 2, &[]); }",
        ),
    ] {
        assert!(
            !gettext_problems("bad.rs", bad).is_empty(),
            "{name} was accepted"
        );
    }
}
