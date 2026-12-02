# Stalwart Sieve Test Action

Run Sieve filters against sample email messages using the Stalwart `sieve-rs` interpreter. No running mail server, account, API key, app password or network access to a mailbox is needed. This is a local behavior test, not a deployment or remote drift check. For deployment use [JMAP Sieve Action](https://github.com/arran4/jmap-sieve-action).

## Getting started

Create a Sieve script and a directory containing paired UTF-8 `.eml` messages and `.json` expectations. Use the same basename for both files. GitHub-hosted runners provide Rust/Cargo; self-hosted runners must install a compatible stable Rust toolchain before using the action.

```yaml
permissions:
  contents: read
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: arran4/stalwart-sieve-test-action@main
        with:
          script: filters.sieve
          cases: testcases
```

Pin a reviewed commit until a stable version is released.

Example `testcases/newsletter.eml`:

```text
From: sender@example.org
To: recipient@example.net
Subject: Newsletter

Example message.
```

Example `testcases/newsletter.json`:

```json
{"fileinto":["News"],"seen":false}
```

Both folder order and presence of the Seen flag are checked. Missing expectations, invalid scripts, execution errors, mismatches and empty test directories fail the action. Includes resolve relative to the main script directory; paths outside that directory are rejected.

## Local execution

Clone this repository and run `cargo run --locked -- /path/to/filter.sieve /path/to/testcases`. No mail is delivered and no mailbox is changed. The action downloads Rust dependencies from crates.io during its build.

## Limitations

The interpreter simulates messages, not a full SMTP or Stalwart server. Mailbox existence, list membership and duplicate checks return false; other external effects are not performed. SMTP envelope and server-side rewriting are not modeled. The assertions currently cover fileinto and Seen only; they do not prove delivery, rejection, redirects or other side effects. Use synthetic fixtures, not private email in public repositories.

This initial implementation retains the existing 0.7 interpreter dependency and locked dependency set for compatibility. The upstream interpreter is AGPL-licensed; confirm compatible project licensing before publishing a stable release.
