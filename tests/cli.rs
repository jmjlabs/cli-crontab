use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn prints_next_three_runs_for_valid_expression() {
    Command::cargo_bin("cli-crontab")
        .unwrap()
        .args(["next", "*/10 * * * *", "-n", "3"])
        .assert()
        .success()
        .stdout(predicate::str::contains("UTC"));
}

#[test]
fn rejects_invalid_cron_expression() {
    Command::cargo_bin("cli-crontab")
        .unwrap()
        .args(["next", "99 * * * *"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("out of bounds"));
}
