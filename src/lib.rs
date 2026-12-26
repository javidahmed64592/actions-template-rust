#![doc = include_str!("../README.md")]

#[cfg(test)]
mod tests {
    //! Checks that the rulesets match the workflows, as a required check without a job blocks every pull request.

    /// Returns the names of the checks that a ruleset requires.
    fn required_checks(ruleset: &str) -> Vec<&str> {
        ruleset
            .split("\"context\": \"")
            .skip(1)
            .filter_map(|rest| rest.split('"').next())
            .collect()
    }

    /// Asserts that a ruleset requires something, and only jobs that the workflow has.
    fn assert_jobs_exist(ruleset: &str, workflow: &str) {
        let checks = required_checks(ruleset);
        assert!(!checks.is_empty(), "the ruleset requires no checks");
        for check in checks {
            assert!(
                workflow.lines().any(|line| line == format!("  {check}:")),
                "no job is called {check}"
            );
        }
    }

    /// The rulesets for `ci.yml` only require its jobs.
    #[test]
    fn ci_rulesets_match_workflow() {
        let workflow = include_str!("../.github/workflows/ci.yml");
        assert_jobs_exist(include_str!("../rulesets/CI - Rust.json"), workflow);
        assert_jobs_exist(include_str!("../rulesets/CI - NPM.json"), workflow);
    }

    /// The ruleset for `build.yml` only requires its jobs.
    #[test]
    fn build_ruleset_matches_workflow() {
        assert_jobs_exist(
            include_str!("../rulesets/Build - Rust.json"),
            include_str!("../.github/workflows/build.yml"),
        );
    }

    /// The ruleset for `docs.yml` only requires its jobs.
    #[test]
    fn docs_ruleset_matches_workflow() {
        assert_jobs_exist(
            include_str!("../rulesets/Docs.json"),
            include_str!("../.github/workflows/docs.yml"),
        );
    }
}
