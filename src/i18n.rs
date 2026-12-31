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

//! Every message Cautes shows goes through this module, the one door to gettext:
//!
//! - plain messages: [`gettext`], [`pgettext`] with a context, [`ngettext`] with a count;
//! - named placeholders: `gettext_f("{name} is free", &[("name", value)])`. They are part of the
//!   message, so a translator sees what each stands for and can move it; `scripts/i18n.sh` gives
//!   xgettext the keywords of both functions;
//! - [`in_english`], for the text that stays in English whatever the locale: the support report and
//!   the JSON of the command line.
//!
//! xgettext reads the messages from the source, so they are string literals at the call, and none of
//! these functions is passed on as a value: the `translations` meta-test refuses anything else.

use std::cell::Cell;

thread_local! {
    /// Whether this thread's messages stay in English: see [`in_english`].
    static ENGLISH: Cell<bool> = const { Cell::new(false) };
}

/// Restores what [`ENGLISH`] was, when dropped: also while a panic unwinds.
struct EnglishGuard {
    before: bool,
}

impl Drop for EnglishGuard {
    fn drop(&mut self) {
        ENGLISH.set(self.before);
    }
}

/// What `work` returns, every message it asks for on this thread in English. A thread that `work`
/// starts is not covered.
pub(crate) fn in_english<T>(work: impl FnOnce() -> T) -> T {
    let _guard = EnglishGuard {
        before: ENGLISH.replace(true),
    };
    work()
}

/// `msgid` translated.
pub(crate) fn gettext(msgid: &str) -> String {
    if ENGLISH.get() {
        return msgid.to_owned();
    }
    #[cfg(test)]
    if let Some(translation) = fake::translation(msgid) {
        return translation;
    }
    gettextrs::gettext(msgid)
}

/// `msgid` translated as `context` asks: one English text can have several translations.
pub(crate) fn pgettext(context: &str, msgid: &str) -> String {
    if ENGLISH.get() {
        return msgid.to_owned();
    }
    #[cfg(test)]
    if let Some(translation) = fake::translation(msgid) {
        return translation;
    }
    gettextrs::pgettext(context, msgid)
}

/// The form of the message for `count`, translated.
pub(crate) fn ngettext(msgid: &str, plural: &str, count: u32) -> String {
    let english = if count == 1 { msgid } else { plural };
    if ENGLISH.get() {
        return english.to_owned();
    }
    #[cfg(test)]
    if let Some(translation) = fake::translation(english) {
        return translation;
    }
    gettextrs::ngettext(msgid, plural, count)
}

/// `msgid` translated, with every `{name}` of `args` replaced by its value.
pub(crate) fn gettext_f(msgid: &str, args: &[(&str, &str)]) -> String {
    substitute(&gettext(msgid), args)
}

/// The singular or the plural form for `count`, translated, with every `{name}` of `args`
/// replaced by its value. The count itself is a placeholder like any other.
pub(crate) fn ngettext_f(msgid: &str, plural: &str, count: u64, args: &[(&str, &str)]) -> String {
    // gettext chooses the form from an unsigned long; a count beyond u32 takes the form of the
    // largest one, which is a plural in every language.
    let selector = u32::try_from(count).unwrap_or(u32::MAX);
    substitute(&ngettext(msgid, plural, selector), args)
}

/// Sentences one after the other, the empty ones left out. How two sentences follow each other is
/// the language's: Chinese puts no space between them.
pub(crate) fn join_sentences(sentences: impl IntoIterator<Item = String>) -> String {
    sentences
        .into_iter()
        .filter(|sentence| !sentence.is_empty())
        .reduce(|first, second| {
            // Translators: two sentences, one after the other. Keep the space if your language
            // writes one there; Chinese does not: "{first}{second}".
            let template = pgettext("two sentences", "{first} {second}");
            substitute(&template, &[("first", &first), ("second", &second)])
        })
        .unwrap_or_default()
}

/// `template` with each `{name}` that `args` names replaced, in one pass: a value is never
/// searched again, and a placeholder `args` does not name stays as it is.
fn substitute(template: &str, args: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let value = after.find('}').and_then(|close| {
            let name = &after[..close];
            args.iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| (*value, close))
        });
        if let Some((value, close)) = value {
            out.push_str(value);
            rest = &after[close + 1..];
        } else {
            out.push('{');
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

/// Translations for the tests, which need no catalogue file and no locale.
#[cfg(test)]
pub(crate) mod fake {
    use std::cell::Cell;

    /// The messages a fake translates, each with its translation.
    type Catalogue = &'static [(&'static str, &'static str)];

    #[derive(Clone, Copy)]
    enum Fake {
        /// Gettext itself, which gives the message as written without a catalogue.
        Off,
        /// Every message in brackets.
        Brackets,
        /// The messages of a catalogue, the rest as written.
        Catalogue(Catalogue),
    }

    thread_local! {
        static FAKE: Cell<Fake> = const { Cell::new(Fake::Off) };
    }

    struct Guard {
        before: Fake,
    }

    impl Drop for Guard {
        fn drop(&mut self) {
            FAKE.set(self.before);
        }
    }

    fn with<T>(fake: Fake, work: impl FnOnce() -> T) -> T {
        let _guard = Guard {
            before: FAKE.replace(fake),
        };
        work()
    }

    /// What `work` returns, every message it asks for on this thread in brackets.
    pub(crate) fn translated<T>(work: impl FnOnce() -> T) -> T {
        with(Fake::Brackets, work)
    }

    /// What `work` returns, the messages of `catalogue` translated on this thread.
    pub(crate) fn with_catalogue<T>(catalogue: Catalogue, work: impl FnOnce() -> T) -> T {
        with(Fake::Catalogue(catalogue), work)
    }

    /// The translation of `msgid`; none while no fake is in use.
    pub(super) fn translation(msgid: &str) -> Option<String> {
        match FAKE.get() {
            Fake::Off => None,
            Fake::Brackets => Some(format!("⟦{msgid}⟧")),
            Fake::Catalogue(catalogue) => Some(
                catalogue
                    .iter()
                    .find(|(message, _)| *message == msgid)
                    .map_or(msgid, |(_, translation)| translation)
                    .to_owned(),
            ),
        }
    }

    /// Whether `text` holds a message that was translated.
    pub(crate) fn is_translated(text: &str) -> bool {
        text.contains(['⟦', '⟧'])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholders_are_replaced_by_name_in_any_order() {
        assert_eq!(
            substitute("{b} then {a}", &[("a", "1"), ("b", "2")]),
            "2 then 1"
        );
    }

    #[test]
    fn a_value_is_not_searched_again() {
        assert_eq!(substitute("{a}", &[("a", "{b}"), ("b", "x")]), "{b}");
    }

    #[test]
    fn unknown_or_unclosed_placeholders_stay() {
        assert_eq!(substitute("{c} {a", &[("a", "1")]), "{c} {a");
        assert_eq!(substitute("100 %", &[]), "100 %");
    }

    #[test]
    fn untranslated_messages_come_back_as_written() {
        // Called through bindings, so xgettext does not extract the samples into the catalogue.
        let one = gettext_f;
        let counted = ngettext_f;
        assert_eq!(one("{n} left", &[("n", "3")]), "3 left");
        assert_eq!(counted("{n} step", "{n} steps", 1, &[("n", "1")]), "1 step");
        assert_eq!(
            counted("{n} step", "{n} steps", 2, &[("n", "2")]),
            "2 steps"
        );
    }

    #[test]
    fn sentences_follow_each_other() {
        let join = |sentences: &[&str]| {
            join_sentences(sentences.iter().map(|sentence| (*sentence).to_owned()))
        };
        assert_eq!(join(&[]), "");
        assert_eq!(join(&["One."]), "One.");
        assert_eq!(
            join(&["One.", "", "Two {n}.", "Three."]),
            "One. Two {n}. Three."
        );
    }

    /// Where [`the_child_joins_with_real_gettext`] finds its catalogue.
    const CATALOGUE_DIR: &str = "CAUTES_TEST_LOCALE_DIR";

    /// What the child prints around the joined sentences.
    const MARK: &str = "joined:";

    /// Two sentences joined by gettext itself, from a compiled catalogue that translates the template
    /// as `template`. The locale belongs to the whole process, so a child does it: this test binary,
    /// running one ignored test.
    fn joined_by_gettext(template: &str) -> String {
        let directory = tempfile::tempdir().expect("a temporary directory");
        let messages = directory.path().join("zh_CN/LC_MESSAGES");
        std::fs::create_dir_all(&messages).expect("the catalogue's directory");
        let source = directory.path().join("zh_CN.po");
        let catalogue = [
            "msgid \"\"",
            "msgstr \"Content-Type: text/plain; charset=UTF-8\\n\"",
            "",
            "msgctxt \"two sentences\"",
            "msgid \"{first} {second}\"",
            &format!("msgstr \"{template}\"\n"),
        ];
        std::fs::write(&source, catalogue.join("\n")).expect("the catalogue is written");
        let compiled = std::process::Command::new("msgfmt")
            .arg("-o")
            .arg(messages.join(format!("{}.mo", crate::config::GETTEXT_PACKAGE)))
            .arg(&source)
            .status()
            .expect("msgfmt runs (it comes with gettext)");
        assert!(compiled.success(), "msgfmt failed: {compiled}");
        // gettext translates nothing in the C locale, C.UTF-8 included, and a machine may have no
        // other: the C.UTF-8 of glibc under another name is one.
        std::os::unix::fs::symlink(
            "/usr/lib/locale/C.utf8",
            directory.path().join("zh_CN.UTF-8"),
        )
        .expect("the locale is linked");
        let child = std::process::Command::new(std::env::current_exe().expect("this binary"))
            .args(["--ignored", "--exact", "--nocapture", "--test-threads=1"])
            .arg("i18n::tests::the_child_joins_with_real_gettext")
            .env(CATALOGUE_DIR, directory.path())
            .env("LOCPATH", directory.path())
            .env("LC_ALL", "zh_CN.UTF-8")
            .env_remove("LANGUAGE")
            .output()
            .expect("the child runs");
        let output = String::from_utf8(child.stdout).expect("UTF-8");
        assert!(child.status.success(), "the child failed: {output}");
        output
            .split(MARK)
            .nth(1)
            .unwrap_or_else(|| panic!("the child printed no sentences: {output}"))
            .to_owned()
    }

    #[test]
    fn chinese_sentences_follow_each_other_without_a_space() {
        assert_eq!(joined_by_gettext("{first}{second}"), "一。二。");
        // An empty translation is none: gettext gives the English template, with its space.
        assert_eq!(joined_by_gettext(""), "一。 二。");
    }

    #[test]
    #[ignore = "the child process of chinese_sentences_follow_each_other_without_a_space"]
    fn the_child_joins_with_real_gettext() {
        use std::io::Write as _;
        let directory = std::env::var_os(CATALOGUE_DIR).expect("the parent names the catalogue");
        // One test and --test-threads=1: it runs on the only thread of the process.
        crate::set_locale();
        crate::init_i18n(std::path::Path::new(&directory));
        let sentences = join_sentences(["一。", "二。"].map(str::to_owned));
        write!(std::io::stdout(), "{MARK}{sentences}{MARK}").expect("the parent reads this");
    }

    #[test]
    fn in_english_keeps_the_message_as_written() {
        let (text, placed) = (gettext, gettext_f);
        let (context, counted) = (pgettext, ngettext);
        fake::translated(|| {
            assert_eq!(text("Name"), "⟦Name⟧");
            assert_eq!(placed("{n} left", &[("n", "3")]), "⟦3 left⟧");
            in_english(|| {
                assert_eq!(text("Name"), "Name");
                assert_eq!(context("a context", "Name"), "Name");
                assert_eq!(counted("step", "steps", 1), "step");
                assert_eq!(counted("step", "steps", 0), "steps");
                in_english(|| assert_eq!(text("Name"), "Name"));
                assert_eq!(text("Name"), "Name", "the inner call ended the outer one");
            });
            assert_eq!(context("a context", "Name"), "⟦Name⟧");
            assert_eq!(counted("step", "steps", 2), "⟦steps⟧");
        });
        assert_eq!(text("Name"), "Name");
    }

    #[test]
    fn in_english_ends_with_a_panic() {
        let text = gettext;
        fake::translated(|| {
            let panicked = std::panic::catch_unwind(|| in_english(|| panic!("in English")));
            assert!(panicked.is_err());
            assert_eq!(text("Name"), "⟦Name⟧");
        });
    }

    #[test]
    fn in_english_covers_its_own_thread_only() {
        let text = gettext;
        in_english(|| {
            let other = std::thread::spawn(move || fake::translated(|| text("Name"))).join();
            assert_eq!(other.expect("the thread ends"), "⟦Name⟧");
        });
    }
}
