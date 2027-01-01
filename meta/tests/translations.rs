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
//! translatable Rust sources keep each string on one line, `scripts/i18n.sh` extracts every string
//! they pass to a gettext function, and every catalog of `po/` is complete.
//!
//! A file with translatable strings that is not listed is never extracted, so its strings are never
//! translated; a listed file that does not exist breaks the extraction. The template is extracted
//! from Rust as C (`scripts/i18n.sh`), and C keeps the indentation after a `\`
//! line continuation that Rust drops, so such a string's msgid never matches the text the app looks
//! up. The continuation rule covers every Rust source under `src/`, listed or not, so a file that
//! gains its first translatable string is already clean.
//!
//! `src/i18n.rs` is the one door to gettext: nothing else but `src/main.rs`, which sets it up, names
//! `gettextrs`. xgettext reads literals only, so every message, plural and context is a literal at
//! the call, and a gettext function is never used as a value: a message that reaches it through a
//! closure would silently stay in English.
//!
//! Every catalog has the shape of the committed template, `po/cautes.pot`, which
//! `scripts/i18n.sh check` holds to the sources. `msgfmt --check` knows nothing of the `{name}`
//! placeholders, and it and `msgcmp` both accept a singular entry where the template has a plural, so
//! the rules are here. They are GX52's (`meta/tests/translations.rs` at 0fc364e, same author and
//! licence), with Cautes's separators and counts.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::LazyLock;

use meta::po::{self, Entry, PluralForms, Translation};
use meta::{edited, repo};
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use regex::Regex;
use repo_meta::flatpak::string_continuation_problems;
use repo_meta::{Problem, report};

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

/// The script that extracts the template.
const EXTRACTOR: &str = "scripts/i18n.sh";

/// The xgettext keywords of `text` that are Cautes's own functions, with named placeholders.
fn placeholder_keywords(text: &str) -> BTreeSet<String> {
    regex(r"--keyword=n?gettext_f[:0-9,]*")
        .find_iter(text)
        .map(|keyword| keyword.as_str().to_owned())
        .collect()
}

/// The template `scripts/i18n.sh` extracts from `files`, Rust or Blueprint; a relative path is the
/// repository's.
fn extract(files: &[String]) -> String {
    let output =
        tempfile::tempdir().unwrap_or_else(|error| panic!("a temporary directory: {error}"));
    let pot = output.path().join("messages.pot");
    let run = Command::new(repo().path(EXTRACTOR))
        .arg("extract")
        .arg(&pot)
        .args(files)
        .output()
        .unwrap_or_else(|error| panic!("{EXTRACTOR} does not run: {error}"));
    assert!(
        run.status.success(),
        "{EXTRACTOR} failed: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    fs::read_to_string(&pot).unwrap_or_default()
}

/// The template extracted from `source`, a Rust file on its own.
fn extract_source(source: &str) -> String {
    let directory = tempfile::tempdir().expect("a temporary directory");
    let path = directory.path().join("sample.rs");
    fs::write(&path, source).expect("the sample is written");
    extract(&[path.display().to_string()])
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

/// `po/meson.build` gives Meson's targets the keywords of the script.
#[test]
fn meson_has_the_keywords_of_the_extractor() {
    let script = placeholder_keywords(&repo().read(EXTRACTOR));
    assert_eq!(script.len(), 2, "{EXTRACTOR}: {script:?}");
    assert_eq!(placeholder_keywords(&repo().read("po/meson.build")), script);
}

/// The extractor reads both forms of the placeholder functions, and no function it does not know.
#[test]
fn the_extractor_reads_the_placeholder_functions() {
    let template = extract_source(
        "fn sample(count: u64) {\n    gettext_f(\"Sample {name}\", &[(\"name\", \"x\")]);\n    \
         ngettext_f(\"{n} sample\", \"{n} samples\", count, &[]);\n    other_f(\"Other\");\n}\n",
    );
    let strings = catalogue_strings(&template);
    for wanted in ["Sample {name}", "{n} sample", "{n} samples"] {
        assert!(
            strings.contains(wanted),
            "{wanted:?} not extracted: {strings:?}"
        );
    }
    assert!(!strings.contains("Other"), "{strings:?}");
}

/// The plural pairs of the template `text`.
fn plural_pairs(text: &str) -> BTreeSet<(String, String)> {
    po::parse(text)
        .unwrap_or_else(|problem| panic!("the template: {problem}"))
        .into_iter()
        .filter_map(|entry| Some((entry.msgid, entry.plural?)))
        .collect()
}

/// Plural pairs that once reached gettext through a closure, so that no translation was ever asked
/// for. Each file is extracted alone: the whole template has some of these pairs from elsewhere.
const PAIRS: [(&str, &[(&str, &str)]); 2] = [
    (
        "src/words/hardware.rs",
        &[
            ("{count} performance core", "{count} performance cores"),
            ("{count} efficiency core", "{count} efficiency cores"),
            (
                "{count} performance core ({threads} threads each)",
                "{count} performance cores ({threads} threads each)",
            ),
            (
                "{count} efficiency core ({threads} threads each)",
                "{count} efficiency cores ({threads} threads each)",
            ),
        ],
    ),
    (
        "src/words/share.rs",
        &[
            ("{n} package", "{n} packages"),
            ("{n} core", "{n} cores"),
            ("{n} thread", "{n} threads"),
        ],
    ),
];

#[test]
fn plurals_are_extracted_as_pairs() {
    for (path, pairs) in PAIRS {
        let found = plural_pairs(&extract(&[path.to_owned()]));
        for (singular, plural) in pairs {
            assert!(
                found.contains(&((*singular).to_owned(), (*plural).to_owned())),
                "{path}: {singular:?} and {plural:?} are not extracted as a pair"
            );
        }
    }
}

/// The negative control: the same pairs through a closure are not extracted.
#[test]
fn plurals_through_a_closure_are_not_extracted() {
    for (path, pairs) in PAIRS {
        let calls = pairs
            .iter()
            .map(|(singular, plural)| format!("    count({singular:?}, {plural:?});\n"))
            .collect::<Vec<String>>()
            .concat();
        let source = format!(
            "fn sample(n: u64) {{\n    gettext(\"One\");\n    \
             let count = |one: &str, many: &str| ngettext_f(one, many, n, &[]);\n{calls}}}\n"
        );
        let found = plural_pairs(&extract_source(&source));
        assert!(found.is_empty(), "{path}: {found:?}");
    }
}

/// Every string literal the listed Rust sources pass to a gettext function reaches the catalogue.
#[test]
fn every_rust_string_reaches_the_catalogue() {
    let rust: Vec<String> = listed(&repo().read(POTFILES))
        .into_iter()
        .filter(|path| has_extension(path, "rs"))
        .collect();
    let catalogue = catalogue_strings(&extract(&rust));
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

/// The committed template.
const TEMPLATE: &str = "po/cautes.pot";

/// The languages Cautes ships, sorted. A language is added here with its catalog and its line in
/// `po/LINGUAS`; the list is written out so that none can be lost by removing those two.
const SHIPPED: [&str; 12] = [
    "cs", "de", "es", "fr", "it", "nl", "pl", "pt_BR", "ru", "sv", "uk", "zh_CN",
];

/// The numbers whose plural forms [`EXPECTED_FORMS`] lists.
const NUMBERS: [u64; 10] = [0, 1, 2, 5, 11, 12, 21, 22, 25, 112];

/// The plural form each number of [`NUMBERS`] takes, by language. A new language needs its row.
const EXPECTED_FORMS: [(&str, [usize; 10]); 12] = [
    ("cs", [2, 0, 1, 2, 2, 2, 2, 2, 2, 2]),
    ("de", [1, 0, 1, 1, 1, 1, 1, 1, 1, 1]),
    ("es", [1, 0, 1, 1, 1, 1, 1, 1, 1, 1]),
    ("fr", [0, 0, 1, 1, 1, 1, 1, 1, 1, 1]),
    ("it", [1, 0, 1, 1, 1, 1, 1, 1, 1, 1]),
    ("nl", [1, 0, 1, 1, 1, 1, 1, 1, 1, 1]),
    ("pl", [2, 0, 1, 2, 2, 2, 2, 1, 2, 2]),
    ("pt_BR", [0, 0, 1, 1, 1, 1, 1, 1, 1, 1]),
    ("ru", [2, 0, 1, 2, 2, 2, 0, 1, 2, 2]),
    ("sv", [1, 0, 1, 1, 1, 1, 1, 1, 1, 1]),
    ("uk", [2, 0, 1, 2, 2, 2, 0, 1, 2, 2]),
    ("zh_CN", [0; 10]),
];

/// Whether `entry` is put between two parts and follows the language's own punctuation: `, ` in
/// English, `、` in Chinese, and a narrow space between groups of digits in French.
fn is_separator(entry: &Entry) -> bool {
    entry.context.as_deref().is_some_and(|context| {
        context.starts_with("joins") || matches!(context, "decimal separator" | "digit grouping")
    })
}

/// How far the plural expression is evaluated to see how many numbers take each form.
const LAST_NUMBER: u64 = 1000;

/// What names a message.
type Key = (Option<String>, String);

fn key(entry: &Entry) -> Key {
    (entry.context.clone(), entry.msgid.clone())
}

/// The placeholders of `text`: `{name}`, `{count}`.
fn placeholders(text: &str) -> BTreeSet<&str> {
    text.match_indices('{')
        .filter_map(|(start, _)| {
            let end = start + text[start..].find('}')?;
            let name = &text[start + 1..end];
            let valid = !name.is_empty()
                && name
                    .chars()
                    .all(|character| character.is_ascii_lowercase() || character == '_');
            valid.then(|| &text[start..=end])
        })
        .collect()
}

/// How many mnemonic marks `text` has: its underscores outside the placeholders.
fn mnemonics(text: &str) -> usize {
    let inside: usize = placeholders(text)
        .into_iter()
        .map(|name| name.matches('_').count() * text.matches(name).count())
        .sum();
    text.matches('_').count() - inside
}

/// The whitespace `text` starts and ends with.
fn edges(text: &str) -> (&str, &str) {
    let start = text.len() - text.trim_start().len();
    let end = text.trim_end().len();
    (&text[..start], &text[end.max(start)..])
}

/// What is wrong with `text`, a translation of `english`, whatever its number.
fn text_problems(entry: &Entry, english: &str, text: &str) -> Vec<String> {
    // A separator may be a space alone.
    if text.is_empty() || !is_separator(entry) && text.trim().is_empty() {
        return vec!["is empty".to_owned()];
    }
    if is_separator(entry) {
        return if text.contains('\n') {
            vec!["is no separator: it has a line break".to_owned()]
        } else {
            Vec::new()
        };
    }
    let mut problems = Vec::new();
    if mnemonics(text) != mnemonics(english) {
        problems.push(format!("has {} mnemonics (_)", mnemonics(text)));
    }
    if edges(text) != edges(english) {
        problems.push("starts or ends with other whitespace".to_owned());
    }
    if text.trim_end().ends_with('…') != english.trim_end().ends_with('…') {
        problems.push("differs in the final …".to_owned());
    }
    if english.ends_with(';') && !text.ends_with(';') {
        problems.push("does not end with a semicolon".to_owned());
    }
    problems
}

/// What is wrong with the placeholders of `text`, where `wanted` are the message's, and
/// `optional` those it may leave out.
fn placeholder_problems(
    text: &str,
    wanted: &BTreeSet<&str>,
    optional: &BTreeSet<&str>,
) -> Vec<String> {
    if text.trim().is_empty() {
        // Reported as empty.
        return Vec::new();
    }
    let found = placeholders(text);
    let missing = wanted
        .difference(&found)
        .filter(|name| !optional.contains(**name))
        .map(|name| format!("has no {name}"));
    let unknown = found
        .difference(wanted)
        .map(|name| format!("has {name}, which the English has not"));
    missing.chain(unknown).collect()
}

/// How many of the numbers up to [`LAST_NUMBER`] take each form.
fn numbers_per_form(forms: &PluralForms) -> Result<Vec<usize>, String> {
    let mut uses = vec![0; forms.count];
    for number in 0..=LAST_NUMBER {
        uses[forms.form(number)?] += 1;
    }
    Ok(uses)
}

/// What is wrong with `entry`, the translation of the template's `english`; `uses` is
/// [`numbers_per_form`].
fn entry_problems(english: &Entry, entry: &Entry, uses: &[usize]) -> Vec<String> {
    let mut problems = Vec::new();
    if entry.fuzzy {
        problems.push("is fuzzy".to_owned());
    }
    let mut wanted = placeholders(&english.msgid);
    match (&english.plural, &entry.translation) {
        (None, Translation::Singular(text)) if entry.plural.is_none() => {
            problems.extend(text_problems(english, &english.msgid, text));
            problems.extend(placeholder_problems(text, &wanted, &BTreeSet::new()));
        }
        (Some(plural), Translation::Plural(forms)) if entry.plural.as_ref() == Some(plural) => {
            // Of both English forms: the singular may leave the number out ("One step"), and so
            // may a form that is used for one number only.
            let left_out: BTreeSet<&str> =
                placeholders(plural).difference(&wanted).copied().collect();
            wanted.extend(&left_out);
            if !forms.keys().copied().eq(0..uses.len()) {
                let found: Vec<usize> = forms.keys().copied().collect();
                problems.push(format!("has the forms {found:?}, not {}", uses.len()));
            }
            for (index, text) in forms {
                let optional = if uses.get(*index) == Some(&1) {
                    left_out.clone()
                } else {
                    BTreeSet::new()
                };
                let found = text_problems(english, &english.msgid, text)
                    .into_iter()
                    .chain(placeholder_problems(text, &wanted, &optional));
                problems.extend(found.map(|problem| format!("form {index} {problem}")));
            }
        }
        _ => problems.push("is a singular where the template has a plural, or the reverse".into()),
    }
    problems
}

/// The `Plural-Forms` of the catalog of `language`, and how many numbers take each form.
fn plural_uses(language: &str, entries: &[Entry]) -> Result<Vec<usize>, String> {
    let value = po::header(entries, "Plural-Forms").ok_or("no Plural-Forms")?;
    let forms = PluralForms::parse(value)?;
    let (_, expected) = EXPECTED_FORMS
        .iter()
        .find(|(known, _)| *known == language)
        .ok_or("no row in EXPECTED_FORMS (meta/tests/translations.rs)")?;
    for (number, expected) in NUMBERS.into_iter().zip(expected) {
        let form = forms.form(number)?;
        if form != *expected {
            return Err(format!("{number} takes plural form {form}, not {expected}"));
        }
    }
    numbers_per_form(&forms)
}

/// Every difference between `catalog`, the text of the catalog of `language`, and what `template`
/// asks for.
fn catalog_problems(language: &str, template: &str, catalog: &str) -> Vec<Problem> {
    let path = format!("po/{language}.po");
    let (template, entries) = match (po::parse(template), po::parse(catalog)) {
        (Ok(template), Ok(entries)) => (template, entries),
        (Err(problem), _) => return vec![Problem::at(TEMPLATE, problem)],
        (_, Err(problem)) => return vec![Problem::at(path, problem)],
    };
    if template.len() < 2 {
        return vec![Problem::at(
            TEMPLATE,
            "no messages: the check would pass on nothing",
        )];
    }
    let mut problems = Vec::new();
    if po::header(&entries, "Language") != Some(language) {
        problems.push(Problem::at(
            &path,
            format!("its Language is not {language}"),
        ));
    }
    let uses = match plural_uses(language, &entries) {
        Ok(uses) => uses,
        Err(problem) => return vec![Problem::at(path, problem)],
    };
    let mut translated = BTreeMap::new();
    for entry in entries.iter().filter(|entry| !entry.msgid.is_empty()) {
        if translated.insert(key(entry), entry).is_some() {
            problems.push(Problem::at(
                &path,
                format!("{:?} is there twice", entry.msgid),
            ));
        }
    }
    for english in template.iter().filter(|entry| !entry.msgid.is_empty()) {
        let found = match translated.remove(&key(english)) {
            Some(entry) => entry_problems(english, entry, &uses),
            None => vec!["is missing: run make i18n-update".to_owned()],
        };
        problems.extend(
            found
                .into_iter()
                .map(|problem| Problem::at(&path, format!("{:?} {problem}", english.msgid))),
        );
    }
    problems.extend(
        translated
            .into_values()
            .map(|entry| Problem::at(&path, format!("{:?} is not in the template", entry.msgid))),
    );
    problems
}

/// The languages `linguas`, the text of `po/LINGUAS`, names.
fn languages(linguas: &str) -> Vec<&str> {
    linguas
        .lines()
        .filter(|line| !line.starts_with('#'))
        .flat_map(str::split_whitespace)
        .collect()
}

/// Every difference between the languages of `linguas`, the catalogs, `files` being the names in
/// `po/`, and `shipped`.
fn linguas_problems(linguas: &str, files: &BTreeSet<String>, shipped: &[&str]) -> Vec<Problem> {
    let named: BTreeSet<&str> = languages(linguas).into_iter().collect();
    let present: BTreeSet<&str> = files
        .iter()
        .filter_map(|name| name.strip_suffix(".po"))
        .collect();
    let shipped: BTreeSet<&str> = shipped.iter().copied().collect();
    let all: BTreeSet<&str> = &(&named | &present) | &shipped;
    all.into_iter()
        .filter_map(|language| {
            let missing: Vec<&str> = [
                (&named, "po/LINGUAS"),
                (&present, "the catalogs po/*.po"),
                (&shipped, "SHIPPED (meta/tests/translations.rs)"),
            ]
            .into_iter()
            .filter(|(languages, _)| !languages.contains(language))
            .map(|(_, place)| place)
            .collect();
            (!missing.is_empty()).then(|| {
                Problem::at(
                    "po/LINGUAS",
                    format!("{language} is not in {}", missing.join(" and ")),
                )
            })
        })
        .collect()
}

#[test]
fn linguas_the_catalogs_and_the_shipped_languages_agree() {
    let files = fs::read_dir(repo().path("po"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    let problems = linguas_problems(&repo().read("po/LINGUAS"), &files, &SHIPPED);
    assert!(problems.is_empty(), "{}", report(&problems));
}

/// The negative control: a language missing from one of the three places, or lost from two of them,
/// is refused, and so is one that only `shipped` still names.
#[test]
fn a_language_missing_somewhere_is_refused() {
    let files = |names: &[&str]| -> BTreeSet<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    };
    let both = files(&["de.po", "fr.po", "cautes.pot"]);
    assert_eq!(
        linguas_problems("# comment\nde\nfr\n", &both, &["de", "fr"]),
        []
    );
    assert_eq!(linguas_problems("", &files(&["cautes.pot"]), &[]), []);
    for (linguas, files, shipped, expected) in [
        ("de\n", &both, ["de", "fr"].as_slice(), "not in po/LINGUAS"),
        (
            "de\nfr\n",
            &files(&["de.po"]),
            &["de", "fr"],
            "not in the catalogs",
        ),
        ("de\nfr\n", &both, &["de"], "not in SHIPPED"),
        // The catalog and its line are removed together.
        (
            "de\n",
            &files(&["de.po"]),
            &["de", "fr"],
            "not in po/LINGUAS and the catalogs",
        ),
    ] {
        let problems = linguas_problems(linguas, files, shipped);
        let text = report(&problems);
        assert_eq!(problems.len(), 1, "{expected}: {text}");
        assert!(text.contains(expected), "{expected}: {text}");
    }
}

/// What is wrong with the messages of `template` themselves: a space at the edge of one, which a
/// translator loses. Only a separator is there for its spaces.
fn template_problems(template: &str) -> Vec<Problem> {
    let entries = match po::parse(template) {
        Ok(entries) => entries,
        Err(problem) => return vec![Problem::at(TEMPLATE, problem)],
    };
    entries
        .iter()
        .filter(|entry| !is_separator(entry))
        .flat_map(|entry| std::iter::once(&entry.msgid).chain(&entry.plural))
        .filter(|text| edges(text) != ("", ""))
        .map(|text| Problem::at(TEMPLATE, format!("{text:?} starts or ends with whitespace")))
        .collect()
}

#[test]
fn no_message_but_a_separator_has_a_space_at_its_edge() {
    let template = repo().read(TEMPLATE);
    let entries = po::parse(&template).unwrap();
    assert!(
        entries.iter().any(is_separator),
        "no separator found: the exception is for nothing"
    );
    let problems = template_problems(&template);
    assert!(problems.is_empty(), "{}", report(&problems));
}

#[test]
fn a_message_with_a_space_at_its_edge_is_refused() {
    assert_eq!(template_problems(SAMPLE_TEMPLATE), []);
    for (from, to) in [
        ("\"Reset {name}\"", "\" Reset {name}\""),
        ("\"Reset {name}\"", "\"Reset {name}\\n\""),
        ("{n} steps in {place}", "{n} steps in {place} "),
        ("\"joins parts\"", "\"between parts\""),
    ] {
        let problems = template_problems(&edited(SAMPLE_TEMPLATE, from, to));
        assert_eq!(problems.len(), 1, "{to}: {}", report(&problems));
    }
}

/// The messages of `catalog`, the text of the catalog of `language`, that gettext does not find once
/// it is compiled: `msgfmt` leaves an empty or a fuzzy one out without a word.
fn lost_in_compiling(language: &str, template: &str, catalog: &str) -> Vec<Problem> {
    let path = format!("po/{language}.po");
    let directory = tempfile::tempdir().expect("a temporary directory");
    let (source, compiled) = (directory.path().join("po"), directory.path().join("mo"));
    fs::write(&source, catalog).expect("the catalog is written");
    let run = |program: &str, arguments: &[&Path]| {
        let output = Command::new(program)
            .env("LC_ALL", "C.UTF-8")
            .args(arguments)
            .output()
            .unwrap_or_else(|error| panic!("{program} (gettext) does not run: {error}"));
        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).into_owned())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).into_owned())
        }
    };
    let read_back = run("msgfmt", &[Path::new("-o"), &compiled, &source])
        .and_then(|_| run("msgunfmt", &[&compiled]))
        .and_then(|text| po::parse(&text));
    let translations = |entries: Vec<Entry>| -> BTreeMap<Key, Translation> {
        entries
            .into_iter()
            .map(|entry| (key(&entry), entry.translation))
            .collect()
    };
    let (wanted, written, found) = match (po::parse(template), po::parse(catalog), read_back) {
        (Ok(wanted), Ok(written), Ok(found)) => {
            (wanted, translations(written), translations(found))
        }
        (Err(problem), _, _) => return vec![Problem::at(TEMPLATE, problem)],
        (_, Err(problem), _) | (_, _, Err(problem)) => return vec![Problem::at(path, problem)],
    };
    wanted
        .iter()
        .filter(|entry| !entry.msgid.is_empty())
        .filter(|entry| {
            let found = found.get(&key(entry));
            found.is_none() || found != written.get(&key(entry))
        })
        .map(|entry| {
            Problem::at(
                &path,
                format!("{:?} is not in the compiled catalog", entry.msgid),
            )
        })
        .collect()
}

#[test]
fn every_message_is_in_the_compiled_catalog() {
    let template = repo().read(TEMPLATE);
    let problems: Vec<Problem> = SHIPPED
        .iter()
        .flat_map(|language| {
            let catalog = repo().read(&format!("po/{language}.po"));
            lost_in_compiling(language, &template, &catalog)
        })
        .collect();
    assert!(problems.is_empty(), "{}", report(&problems));
}

#[test]
fn a_message_lost_in_compiling_is_refused() {
    for (language, catalog) in [("de", GERMAN.to_owned()), ("ru", russian())] {
        assert_eq!(lost_in_compiling(language, SAMPLE_TEMPLATE, &catalog), []);
    }
    let reset = "msgid \"Reset {name}\"";
    for (from, to) in [
        // An empty separator does not join without a space: gettext gives the English one.
        ("msgstr \", \"", "msgstr \"\"".to_owned()),
        (reset, format!("#, fuzzy\n{reset}")),
        (reset, "msgid \"Reset\"".to_owned()),
    ] {
        let problems = lost_in_compiling("de", SAMPLE_TEMPLATE, &edited(GERMAN, from, &to));
        assert_eq!(problems.len(), 1, "{to}: {}", report(&problems));
    }
}

#[test]
fn every_catalog_is_complete_and_has_the_shape_of_the_template() {
    let template = repo().read(TEMPLATE);
    let problems: Vec<Problem> = SHIPPED
        .iter()
        .flat_map(|language| {
            let catalog = repo().read(&format!("po/{language}.po"));
            catalog_problems(language, &template, &catalog)
        })
        .collect();
    assert!(problems.is_empty(), "{}", report(&problems));
}

/// A template with every kind of message.
const SAMPLE_TEMPLATE: &str = r#"
msgid ""
msgstr ""

msgid "_Export…"
msgstr ""

msgid "Reset {name}"
msgstr ""

msgid "CPU;memory;"
msgstr ""

msgctxt "joins parts"
msgid ", "
msgstr ""

msgid "One step in {place}"
msgid_plural "{n} steps in {place}"
msgstr[0] ""
msgstr[1] ""
"#;

const GERMAN: &str = r#"
msgid ""
msgstr ""
"Language: de\n"
"Content-Type: text/plain; charset=UTF-8\n"
"Plural-Forms: nplurals=2; plural=(n != 1);\n"

msgid "_Export…"
msgstr "_Exportieren…"

msgid "Reset {name}"
msgstr "{name} zurücksetzen"

msgid "CPU;memory;"
msgstr "CPU;Speicher;"

msgctxt "joins parts"
msgid ", "
msgstr ", "

msgid "One step in {place}"
msgid_plural "{n} steps in {place}"
msgstr[0] "Ein Schritt in {place}"
msgstr[1] "{n} Schritte in {place}"
"#;

/// The Russian one is [`GERMAN`] with other plurals: only they matter.
fn russian() -> String {
    let header = edited(GERMAN, "Language: de", "Language: ru");
    let forms = edited(
        &header,
        "nplurals=2; plural=(n != 1);",
        "nplurals=3; plural=(n%10==1 && n%100!=11 ? 0 : n%10>=2 && n%10<=4 && (n%100<10 || n%100>=20) ? 1 : 2);",
    );
    let one = edited(&forms, "Ein Schritt", "{n} шаг");
    edited(
        &one,
        "msgstr[1] \"{n} Schritte in {place}\"",
        "msgstr[1] \"{n} шага in {place}\"\nmsgstr[2] \"{n} шагов in {place}\"",
    )
}

/// Asserts that `catalog` has exactly one problem, one that says `expected`.
fn assert_refused(language: &str, catalog: &str, expected: &str) {
    let problems = catalog_problems(language, SAMPLE_TEMPLATE, catalog);
    let text = report(&problems);
    assert_eq!(problems.len(), 1, "{expected}: {text}");
    assert!(text.contains(expected), "{expected}: {text}");
}

#[test]
fn a_sound_catalog_is_accepted() {
    for (language, catalog) in [("de", GERMAN.to_owned()), ("ru", russian())] {
        let problems = catalog_problems(language, SAMPLE_TEMPLATE, &catalog);
        assert!(problems.is_empty(), "{}", report(&problems));
    }
}

#[test]
fn a_separator_follows_the_language() {
    // Chinese; and the narrow no-break space between groups of digits in French.
    for separator in ["、", "\u{202f}", " "] {
        let catalog = edited(GERMAN, "msgstr \", \"", &format!("msgstr \"{separator}\""));
        assert_eq!(catalog_problems("de", SAMPLE_TEMPLATE, &catalog), []);
    }
    for (separator, expected) in [
        ("", "is empty"),
        ("\\n", "is no separator"),
        (",\\n-", "is no separator"),
        ("{name}", "has {name}"),
    ] {
        let broken = edited(GERMAN, "msgstr \", \"", &format!("msgstr \"{separator}\""));
        assert_refused("de", &broken, expected);
    }
}

#[test]
fn an_incomplete_catalog_is_refused() {
    let reset = "msgid \"Reset {name}\"\nmsgstr \"{name} zurücksetzen\"\n";
    assert_refused("de", &edited(GERMAN, reset, ""), "is missing");
    let extra = format!("{reset}\nmsgid \"Old\"\nmsgstr \"Alt\"\n");
    assert_refused(
        "de",
        &edited(GERMAN, reset, &extra),
        "is not in the template",
    );
    let twice = format!("{reset}\n{reset}");
    assert_refused("de", &edited(GERMAN, reset, &twice), "is there twice");
    let fuzzy = format!("#, fuzzy\n{reset}");
    assert_refused("de", &edited(GERMAN, reset, &fuzzy), "is fuzzy");
    assert_refused(
        "de",
        &edited(GERMAN, "\"{name} zurücksetzen\"", "\"\""),
        "is empty",
    );
}

#[test]
fn a_text_unlike_the_english_is_refused() {
    for (from, to, expected) in [
        ("{name} zurücksetzen", "Zurücksetzen", "has no {name}"),
        ("{name} zurücksetzen", "{name} {nome}", "has {nome}"),
        ("_Exportieren…", "Exportieren…", "has 0 mnemonics"),
        ("_Exportieren…", "_Ex_portieren…", "has 2 mnemonics"),
        ("_Exportieren…", "_Exportieren", "differs in the final …"),
        ("\"{name} zurück", "\" {name} zurück", "whitespace"),
        ("CPU;Speicher;", "CPU;Speicher", "semicolon"),
        ("Language: de", "Language: nl", "Language is not de"),
    ] {
        assert_refused("de", &edited(GERMAN, from, to), expected);
    }
}

#[test]
fn a_plural_turned_into_a_singular_is_refused() {
    let start = GERMAN.find("msgid \"One step").unwrap();
    let singular = format!(
        "{}msgid \"One step in {{place}}\"\nmsgstr \"Ein Schritt in {{place}}\"\n",
        &GERMAN[..start]
    );
    assert_refused(
        "de",
        &singular,
        "is a singular where the template has a plural",
    );
}

#[test]
fn every_plural_form_is_needed() {
    let last = "msgstr[2] \"{n} шагов in {place}\"\n";
    assert_refused(
        "ru",
        &edited(&russian(), last, ""),
        "has the forms [0, 1], not 3",
    );
    let empty = edited(&russian(), last, "msgstr[2] \"\"\n");
    assert_refused("ru", &empty, "form 2 is empty");
}

/// The English singular has no `{n}`, and the German one needs none: it is for 1 only. The
/// Russian one is for 21 too.
#[test]
fn a_form_for_several_numbers_needs_the_count() {
    let without = edited(&russian(), "{n} шаг", "Один шаг");
    assert_refused("ru", &without, "form 0 has no {n}");
    let other = edited(GERMAN, "{n} Schritte", "Schritte");
    assert_refused("de", &other, "form 1 has no {n}");
    // Only the count may be left out.
    let place = edited(GERMAN, "Ein Schritt in {place}", "Ein Schritt");
    assert_refused("de", &place, "form 0 has no {place}");
}

#[test]
fn a_wrong_plural_rule_is_refused() {
    let french = edited(GERMAN, "(n != 1)", "(n > 1)");
    assert_refused("de", &french, "0 takes plural form 0, not 1");
    // Without the exception for the teens, 12 would read as 2 does.
    let russian = edited(&russian(), "n%10<=4 && (n%100<10 || n%100>=20)", "n%10<=4");
    assert_refused("ru", &russian, "12 takes plural form 1, not 2");
    let unknown = edited(GERMAN, "Language: de", "Language: xx");
    assert_refused("xx", &unknown, "EXPECTED_FORMS");
}
