//! Checks a spec against `docs/spec-template.md`.

use std::collections::HashMap;
use std::fmt;

#[derive(Debug)]
pub struct Spec {
    pub feature: String,
    pub functionalities: Vec<Functionality>,
}

#[derive(Debug)]
pub struct Functionality {
    pub name: String,
    pub line: usize,
    pub critical: Vec<Critical>,
    pub scenarios: Vec<Scenario>,
}

#[derive(Debug)]
pub struct Scenario {
    pub title: String,
    pub line: usize,
    pub verifier: Verifier,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verifier {
    Types,
    Test,
    Review,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Critical {
    Security,
    Privacy,
    Data,
    Performance,
}

#[derive(Debug, PartialEq, Eq)]
pub struct FormatError {
    pub line: usize,
    pub message: String,
}

impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.line, self.message)
    }
}

/// Returns every departure from the template, sorted by line.
pub fn parse(text: &str) -> Result<Spec, Vec<FormatError>> {
    let mut parser = Parser::default();
    for (index, line) in text.lines().enumerate() {
        parser.line(index + 1, line);
    }
    parser.finish(text.lines().count())
}

#[derive(Default)]
struct Parser {
    started: bool,
    feature: Option<(usize, String)>,
    has_purpose: bool,
    functionalities: Vec<Draft>,
    errors: Vec<FormatError>,
}

struct Draft {
    functionality: Functionality,
    has_rule: bool,
    has_critical: bool,
    open_scenario: Option<(usize, String)>,
}

impl Parser {
    fn line(&mut self, number: usize, line: &str) {
        if line.trim().is_empty() {
            self.close_scenario();
            return;
        }
        let heading = heading(line);
        if !self.started && !matches!(heading, Some((1, _))) {
            self.error(number, "a spec opens with its `# Feature` heading");
        }
        self.started = true;
        if let Some((level, name)) = heading {
            self.close_scenario();
            match level {
                1 => self.feature(number, name),
                2 => self.functionality(number, name),
                _ => self.error(number, "only `#` and `##` headings are allowed"),
            }
        } else if self.functionalities.is_empty() {
            self.purpose(number, line);
        } else if line.starts_with("- ") {
            self.close_scenario();
            self.scenario(number, line);
        } else if line.starts_with(char::is_whitespace) {
            self.scenario_text(number, line.trim());
        } else {
            self.close_scenario();
            self.rule_text(number, line);
        }
    }

    fn feature(&mut self, number: usize, name: &str) {
        if self.feature.is_some() {
            self.error(number, "a spec has one `# Feature` heading");
        } else if name.is_empty() {
            self.error(number, "the feature heading is empty");
        } else {
            self.feature = Some((number, name.to_owned()));
        }
    }

    fn purpose(&mut self, number: usize, line: &str) {
        if line.starts_with("- ") || line.starts_with("Critical:") {
            self.error(
                number,
                "scenarios and `Critical:` belong under a `## Functionality`",
            );
        } else if !is_prose(line) {
            self.error(number, NOT_PROSE);
        } else {
            self.has_purpose = true;
        }
    }

    fn functionality(&mut self, number: usize, name: &str) {
        if name.is_empty() {
            self.error(number, "the functionality heading is empty");
        }
        self.functionalities.push(Draft {
            functionality: Functionality {
                name: name.to_owned(),
                line: number,
                critical: Vec::new(),
                scenarios: Vec::new(),
            },
            has_rule: false,
            has_critical: false,
            open_scenario: None,
        });
    }

    fn rule_text(&mut self, number: usize, line: &str) {
        let draft = self.current();
        if !draft.functionality.scenarios.is_empty() {
            self.error(
                number,
                "nothing but scenarios may follow a functionality's first scenario",
            );
        } else if let Some(list) = line.strip_prefix("Critical:") {
            if draft.has_rule || draft.has_critical {
                self.error(number, "`Critical:` is one line, before the rule");
            } else {
                draft.has_critical = true;
                self.critical(number, list);
            }
        } else if !is_prose(line) {
            self.error(number, NOT_PROSE);
        } else {
            draft.has_rule = true;
        }
    }

    fn critical(&mut self, number: usize, list: &str) {
        if list.trim().is_empty() {
            self.error(number, "`Critical:` names at least one area");
            return;
        }
        let mut areas = Vec::new();
        for value in list.split(',').map(str::trim) {
            match critical_from_str(value) {
                Some(area) if areas.contains(&area) => {
                    self.error(number, format!("`{value}` is listed twice"));
                }
                Some(area) => areas.push(area),
                None => self.error(
                    number,
                    format!("`{value}` is not one of security, privacy, data, performance"),
                ),
            }
        }
        self.current().functionality.critical = areas;
    }

    fn scenario(&mut self, number: usize, line: &str) {
        if !self.current().has_rule {
            self.error(
                number,
                "a functionality states its rule before its scenarios",
            );
        }
        // Opened even when malformed, so its example lines aren't each reported as stray.
        self.current().open_scenario = Some((number, String::new()));
        let Some((title, verifier)) = scenario_item(line) else {
            self.error(
                number,
                "a scenario reads `- **title** `types | test | review``",
            );
            return;
        };
        let Some(verifier) = verifier_from_str(verifier) else {
            self.error(
                number,
                format!("`{verifier}` is not one of types, test, review"),
            );
            return;
        };
        if normalize(title).is_empty() {
            self.error(
                number,
                "a scenario title needs a letter or digit, to name its test",
            );
            return;
        }
        self.current().functionality.scenarios.push(Scenario {
            title: title.to_owned(),
            line: number,
            verifier,
        });
    }

    fn scenario_text(&mut self, number: usize, text: &str) {
        match &mut self.current().open_scenario {
            Some((_, body)) => {
                if !body.is_empty() {
                    body.push(' ');
                }
                body.push_str(text);
            }
            None => self.error(number, "an indented line belongs to a scenario"),
        }
    }

    fn close_scenario(&mut self) {
        let Some(draft) = self.functionalities.last_mut() else {
            return;
        };
        if let Some((number, body)) = draft.open_scenario.take()
            && !is_given_when_then(&body)
        {
            self.error(
                number,
                "a scenario's next lines read `GIVEN … WHEN … THEN …`",
            );
        }
    }

    fn finish(mut self, last_line: usize) -> Result<Spec, Vec<FormatError>> {
        self.close_scenario();
        let end = last_line.max(1);
        match self.feature {
            None if !self.started => self.error(end, "a spec opens with its `# Feature` heading"),
            Some((line, _)) if !self.has_purpose => {
                self.error(line, "the feature heading is followed by its purpose");
            }
            _ => {}
        }
        if self.functionalities.is_empty() {
            self.error(end, "a spec has at least one `## Functionality`");
        }
        for draft in &self.functionalities {
            let Functionality {
                line,
                ref scenarios,
                ..
            } = draft.functionality;
            if !draft.has_rule {
                self.errors
                    .push(error(line, "a functionality states its rule"));
            }
            if scenarios.is_empty() {
                self.errors
                    .push(error(line, "a functionality has at least one scenario"));
            }
        }
        let functionalities: Vec<Functionality> = self
            .functionalities
            .into_iter()
            .map(|draft| draft.functionality)
            .collect();
        self.errors.extend(duplicates(
            functionalities.iter().map(|f| (f.name.as_str(), f.line)),
            "functionality",
        ));
        self.errors.extend(duplicates(
            functionalities
                .iter()
                .flat_map(|f| &f.scenarios)
                .map(|s| (s.title.as_str(), s.line)),
            "scenario title",
        ));

        match self.feature {
            Some((_, feature)) if self.errors.is_empty() => Ok(Spec {
                feature,
                functionalities,
            }),
            _ => {
                self.errors.sort_by_key(|error| error.line);
                Err(self.errors)
            }
        }
    }

    fn current(&mut self) -> &mut Draft {
        self.functionalities
            .last_mut()
            .expect("a line inside a functionality follows its heading")
    }

    fn error(&mut self, line: usize, message: impl Into<String>) {
        self.errors.push(error(line, message));
    }
}

fn error(line: usize, message: impl Into<String>) -> FormatError {
    FormatError {
        line,
        message: message.into(),
    }
}

fn heading(line: &str) -> Option<(usize, &str)> {
    let name = line.trim_start_matches('#');
    let level = line.len() - name.len();
    (level > 0 && (name.is_empty() || name.starts_with(' '))).then_some((level, name.trim()))
}

const NOT_PROSE: &str = "a purpose or rule is prose: no lists, tables, quotes, code or HTML";

fn is_prose(line: &str) -> bool {
    let indented_code = line.starts_with('\t') || line.starts_with("    ");
    let line = line.trim_start();
    let after_digits = line.trim_start_matches(|c: char| c.is_ascii_digit());
    let numbered = after_digits.len() < line.len()
        && (after_digits.starts_with(". ") || after_digits.starts_with(") "));
    let block = ["- ", "* ", "+ ", ">", "|", "```", "~~~", "<"]
        .iter()
        .any(|start| line.starts_with(start));
    !indented_code && !numbered && !block
}

fn scenario_item(line: &str) -> Option<(&str, &str)> {
    let rest = line.strip_prefix("- **")?;
    let (title, rest) = rest.split_once("**")?;
    let verifier = rest.trim().strip_prefix('`')?.strip_suffix('`')?;
    let title = title.trim();
    (!title.is_empty()).then_some((title, verifier.trim()))
}

fn is_given_when_then(body: &str) -> bool {
    let Some(rest) = body.strip_prefix("GIVEN ") else {
        return false;
    };
    let Some((given, rest)) = rest.split_once(" WHEN ") else {
        return false;
    };
    let Some((when, then)) = rest.split_once(" THEN ") else {
        return false;
    };
    [given, when, then]
        .iter()
        .all(|clause| !clause.trim().is_empty())
}

fn duplicates<'a>(names: impl Iterator<Item = (&'a str, usize)>, kind: &str) -> Vec<FormatError> {
    let mut first_seen: HashMap<String, (&str, usize)> = HashMap::new();
    let mut errors = Vec::new();
    for (name, line) in names {
        match first_seen.get(&normalize(name)) {
            Some((first, first_line)) => errors.push(error(
                line,
                format!("{kind} `{name}` collides with `{first}` on line {first_line}"),
            )),
            None => {
                first_seen.insert(normalize(name), (name, line));
            }
        }
    }
    errors
}

fn normalize(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn verifier_from_str(value: &str) -> Option<Verifier> {
    match value {
        "types" => Some(Verifier::Types),
        "test" => Some(Verifier::Test),
        "review" => Some(Verifier::Review),
        _ => None,
    }
}

fn critical_from_str(value: &str) -> Option<Critical> {
    match value {
        "security" => Some(Critical::Security),
        "privacy" => Some(Critical::Privacy),
        "data" => Some(Critical::Data),
        "performance" => Some(Critical::Performance),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID: &str = "\
# Set logging

Recording the sets a lifter performs.

## Log a set

Critical: data, privacy

A set is logged with its load and reps, so progress can be tracked.

- **logs a set with load and reps** `test`
  GIVEN a planned exercise WHEN a set of 5 at 100 kg is logged
  THEN the set is stored with 5 reps at 100 kg

- **rejects negative reps** `types`
  GIVEN a set WHEN reps are negative THEN it cannot be built

## Delete a set

A logged set can be deleted.

- **deletes a set** `review`
  GIVEN a logged set WHEN it is deleted THEN it is gone
";

    fn messages(text: &str) -> Vec<(usize, String)> {
        parse(text)
            .expect_err("the spec should be rejected")
            .into_iter()
            .map(|error| (error.line, error.message))
            .collect()
    }

    fn rejects(text: &str, line: usize, fragment: &str) {
        let errors = messages(text);
        assert!(
            errors
                .iter()
                .any(|(l, m)| *l == line && m.contains(fragment)),
            "expected `{fragment}` on line {line}, got {errors:#?}"
        );
    }

    #[test]
    fn parses_a_spec_that_follows_the_template() {
        let spec = parse(VALID).expect("valid spec");

        assert_eq!(spec.feature, "Set logging");
        let [log, delete] = spec.functionalities.as_slice() else {
            panic!("two functionalities expected");
        };
        assert_eq!(log.name, "Log a set");
        assert_eq!(log.line, 5);
        assert_eq!(log.critical, [Critical::Data, Critical::Privacy]);
        let titles: Vec<_> = log
            .scenarios
            .iter()
            .map(|s| (s.title.as_str(), s.verifier))
            .collect();
        assert_eq!(
            titles,
            [
                ("logs a set with load and reps", Verifier::Test),
                ("rejects negative reps", Verifier::Types),
            ]
        );
        assert_eq!(log.scenarios[1].line, 15);
        assert!(delete.critical.is_empty());
        assert_eq!(delete.scenarios[0].verifier, Verifier::Review);
    }

    #[test]
    fn rejects_text_before_the_feature_heading() {
        rejects("Intro\n\n# F\n", 1, "opens with");
    }

    #[test]
    fn reports_a_missing_feature_heading_once() {
        let text = VALID.replace("# Set logging\n", "");
        let missing: Vec<_> = messages(&text)
            .into_iter()
            .filter(|(_, message)| message.contains("opens with"))
            .collect();
        assert_eq!(missing.len(), 1, "{missing:#?}");
    }

    #[test]
    fn rejects_an_empty_spec() {
        rejects("", 1, "opens with");
    }

    #[test]
    fn rejects_a_second_feature_heading() {
        rejects(
            &VALID.replace("## Delete a set", "# Delete a set"),
            18,
            "one `# Feature`",
        );
    }

    #[test]
    fn rejects_a_functionality_heading_without_a_name() {
        let text = VALID.replace("## Delete a set", "##");
        assert_eq!(
            messages(&text),
            [(18, "the functionality heading is empty".to_owned())]
        );
    }

    #[test]
    fn rejects_deeper_headings() {
        rejects(
            &VALID.replace("## Delete a set", "### Delete a set"),
            18,
            "only `#` and `##`",
        );
    }

    #[test]
    fn rejects_a_missing_purpose() {
        rejects(
            &VALID.replace("Recording the sets a lifter performs.\n", ""),
            1,
            "purpose",
        );
    }

    #[test]
    fn rejects_a_spec_without_functionalities() {
        rejects("# F\n\nPurpose.\n", 3, "at least one `## Functionality`");
    }

    #[test]
    fn rejects_a_functionality_without_a_rule() {
        let text = VALID.replace("A logged set can be deleted.\n", "");
        rejects(&text, 18, "states its rule");
    }

    #[test]
    fn rejects_a_functionality_without_scenarios() {
        let text = "# F\n\nPurpose.\n\n## G\n\nThe rule.\n";
        rejects(text, 5, "at least one scenario");
    }

    #[test]
    fn rejects_a_rule_that_is_not_prose() {
        let rule = "A set is logged with its load and reps, so progress can be tracked.";
        for block in [
            "* a bullet",
            "1. a step",
            "| a | table |",
            "```",
            "> a quote",
            "<br>",
        ] {
            rejects(&VALID.replace(rule, block), 9, "is prose");
        }
    }

    #[test]
    fn rejects_a_purpose_that_is_not_prose() {
        rejects(
            &VALID.replace("Recording the sets", "> Recording the sets"),
            3,
            "is prose",
        );
    }

    #[test]
    fn rejects_indented_code_in_the_purpose() {
        for code in ["    let code = 1;", "\tlet code = 1;"] {
            let text = VALID.replace(
                "Recording the sets",
                &format!("Recording.\n\n{code}\n\nThe sets"),
            );
            rejects(&text, 5, "is prose");
        }
    }

    #[test]
    fn accepts_a_rule_that_starts_with_a_number() {
        let rule = "A set is logged with its load and reps, so progress can be tracked.";
        parse(&VALID.replace(rule, "5 reps at most are logged per set."))
            .expect("prose starting with a number");
    }

    #[test]
    fn rejects_a_blank_line_inside_a_scenario() {
        let text = VALID.replace("deleted THEN it is gone", "deleted\n\n  THEN it is gone");
        rejects(&text, 22, "GIVEN … WHEN … THEN");
    }

    #[test]
    fn rejects_an_unknown_critical_area() {
        rejects(
            &VALID.replace("data, privacy", "data, money"),
            7,
            "`money` is not one of",
        );
    }

    #[test]
    fn rejects_a_repeated_critical_area() {
        rejects(
            &VALID.replace("data, privacy", "data, data"),
            7,
            "listed twice",
        );
    }

    #[test]
    fn rejects_an_empty_critical_line() {
        rejects(
            &VALID.replace("Critical: data, privacy", "Critical:"),
            7,
            "at least one area",
        );
    }

    #[test]
    fn rejects_a_second_critical_line() {
        let text = VALID.replace(
            "Critical: data, privacy\n",
            "Critical: money\nCritical: data\n",
        );
        rejects(&text, 8, "one line, before the rule");
    }

    #[test]
    fn rejects_critical_after_the_rule() {
        let text = VALID.replace(
            "Critical: data, privacy\n\nA set is logged",
            "A set is logged with load.\n\nCritical: data\n\nA set is logged",
        );
        rejects(&text, 9, "before the rule");
    }

    #[test]
    fn rejects_an_unknown_verifier() {
        rejects(
            &VALID.replace("`types`", "`proof`"),
            15,
            "`proof` is not one of",
        );
    }

    #[test]
    fn rejects_a_scenario_without_a_title() {
        rejects(
            &VALID.replace("- **deletes a set** `review`", "- deletes a set `review`"),
            22,
            "a scenario reads",
        );
    }

    #[test]
    fn rejects_a_scenario_title_that_cannot_name_a_test() {
        rejects(
            &VALID.replace("**deletes a set**", "**—**"),
            22,
            "letter or digit",
        );
    }

    #[test]
    fn rejects_a_scenario_without_a_verifier() {
        rejects(
            &VALID.replace("**deletes a set** `review`", "**deletes a set**"),
            22,
            "a scenario reads",
        );
    }

    #[test]
    fn rejects_a_scenario_out_of_given_when_then_order() {
        let text = VALID.replace(
            "GIVEN a set WHEN reps are negative THEN it cannot be built",
            "WHEN reps are negative GIVEN a set THEN it cannot be built",
        );
        rejects(&text, 15, "GIVEN … WHEN … THEN");
    }

    #[test]
    fn rejects_a_scenario_missing_then() {
        let text = VALID.replace(" THEN it is gone", "");
        rejects(&text, 22, "GIVEN … WHEN … THEN");
    }

    #[test]
    fn rejects_a_scenario_without_its_example() {
        let text = VALID.replace(
            "  GIVEN a logged set WHEN it is deleted THEN it is gone\n",
            "",
        );
        rejects(&text, 22, "GIVEN … WHEN … THEN");
    }

    #[test]
    fn rejects_text_after_the_scenarios() {
        rejects(
            &format!("{VALID}\nA closing note.\n"),
            25,
            "nothing but scenarios",
        );
    }

    #[test]
    fn rejects_scenario_titles_that_collide_as_test_names() {
        let text = VALID.replace("**deletes a set**", "**Rejects_negative-reps**");
        rejects(
            &text,
            22,
            "collides with `rejects negative reps` on line 15",
        );
    }

    #[test]
    fn rejects_functionalities_with_the_same_name() {
        rejects(
            &VALID.replace("## Delete a set", "## Log a set"),
            18,
            "collides with `Log a set`",
        );
    }

    #[test]
    fn reports_every_error_not_only_the_first() {
        let text = VALID
            .replace("`types`", "`proof`")
            .replace("data, privacy", "money");
        assert_eq!(messages(&text).len(), 2);
    }
}
