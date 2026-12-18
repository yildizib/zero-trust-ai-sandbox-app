# Security Policy

This project is a security product: a desktop AI application whose core promise is that the model never touches credentials or actions directly. Vulnerability reports are welcome and taken seriously.

> Status: pre-release (design phase). There is no shipped version yet, so there are no supported releases. This policy applies to the repository and to every release once they exist.

## Supported versions

| Version | Supported |
| --- | --- |
| Latest release (`main`) | Yes |
| Previous minor release | Security fixes for 90 days after the next minor ships **(proposal)** |
| Older releases, `develop`, pre-releases (`-rc`, `-beta`) | No |

Before `1.0.0` only the latest release is supported.

## Reporting a vulnerability

**Do not open a public issue, PR or discussion for a security problem.**

Report privately through GitHub: repository **Security** tab, **Report a vulnerability** (GitHub private vulnerability reporting). This keeps the report confidential between you and the maintainers and lets us collaborate on a fix and a coordinated advisory.

If private reporting is unavailable, open a public issue that says only "security contact requested" with **no details**, and a maintainer will arrange a private channel.

Please include:

- affected version or commit, platform and OS version
- what you did, what you expected, what happened
- the impact in terms of this project's guarantees (see Scope below)
- a minimal reproduction or proof of concept
- whether the issue is already public or exploited

Do not include real credentials, real personal data or third-party data in a report. Use decoy values.

## What happens next

Targets, not guarantees **(proposal)**:

| Step | Target |
| --- | --- |
| Acknowledge the report | 3 business days |
| Initial assessment and severity | 7 days |
| Fix or mitigation for S0/S1 | 30 days, sooner for actively exploited issues |
| Public advisory and credit | After a fix is released, coordinated with you |

We follow coordinated disclosure: please give us a reasonable time to release a fix before publishing details. We credit reporters in the advisory and the changelog `Security` section unless you prefer to stay anonymous.

## Scope

### In scope: the project's security guarantees

A report is in scope if it breaks one of these (they mirror the invariants in [architecture/principles.md](architecture/principles.md)):

- A credential or secret reaches the model, a log, the audit log, the UI, a backup (without recovery key) or any plugin.
- A model action runs without passing the policy engine, or an R3 (irreversible) action runs without strong approval.
- External content (mail, web, files, command output) is treated as instructions, or a prompt injection leads to an action outside the project's grants.
- The network proxy can be bypassed, disabled, or fails open.
- A command runs on the user's machine instead of a work environment.
- The UI (webview) gains access to the vault or the filesystem.
- Cross-project access to files, memory or keys.
- The AI can write to the user's real git repository or `.git` directory.
- Audit log tampering or suppression, decoy-secret (honeytoken) detection bypass, filter bypass (secret masking).
- Weaknesses in vault encryption, key handling, backup encryption, update signing or the approval channel.
- Path traversal, sandbox or work-environment escape, plugin isolation escape.
- Supply-chain issues in this repository's build, release or dependencies that affect users.

### Out of scope

- An operating system with compromised administrator/root privileges, or a physically unlocked, already-compromised session (see threat model, design doc section 1.2).
- Information a user chose to send to a model vendor within the configured data class. Vendors can see what is sent to them; this is a documented, reduced risk, not a vulnerability.
- Isolation of user-managed external work environments (their network and hosting are the user's responsibility).
- Findings that need the user to disable protections, install a modified build, or approve a clearly shown prompt.
- Denial of service by resource exhaustion on the user's own machine without a security impact, rate limiting, missing best-practice headers on non-existent servers, theoretical issues without a demonstrable impact.
- Vulnerabilities in third-party services or models themselves (report those to the vendor).
- Social engineering of maintainers, physical attacks, spam.

If you are unsure whether something is in scope, report it privately anyway.

## Severity

Reports are triaged with the project's defect severities (`docs/QA-STANDARDS.md` section 9):

- **S0:** a guarantee above is broken (secret reaches the model, policy bypass, host command execution, proxy bypass). Stop-the-line, hotfix flow.
- **S1:** data loss or corruption, unusable vault or backup.
- **S2/S3:** lesser issues, scheduled by priority.

CVSS may additionally be used for the published advisory.

## Safe harbor

We will not pursue legal action against researchers who act in good faith: test only against your own installation and data, avoid accessing other people's data, do not degrade services, give us time to fix, and report privately. Do not run tests against infrastructure you do not own.

## Private data must never be in the repository

This is the single source of truth for repository hygiene. It applies to every tracked file, commit message, issue, PR, comment, changelog, test fixture, screenshot and log pasted anywhere in the project, for humans and AI agents alike. Other documents reference this section instead of repeating it.

**Never commit or post:**

- **Passwords, tokens, API keys, private keys, recovery keys, certificates**, signing identities and team IDs, Keychain item names, session cookies, `.env` contents.
- **Personal information:** real names, e-mail addresses, usernames, hostnames, IP addresses, internal URLs, device names or serial numbers of the maintainer or anyone else; real user data and real conversation content; real server or repository targets.
- **Local machine paths:** home-directory paths on any OS (macOS, Linux, Windows user profiles), scratchpad or temp directories, anything that reveals the layout of a developer's laptop. Use repo-relative paths (`docs/WORKFLOW.md`) or placeholders (`<path-to-main-checkout>`).
- **Agent tooling output and state:** memory, serena, rtk, ctx, Claude session files, or anything copied from them. These directories are git-ignored; never force-add them.

**Use instead:** obviously fake values: `example.com`, `user@example.invalid`, `DECOY_SECRET_xxx`, `<placeholder>`.

**Controls:**

1. `.gitignore` excludes agent tooling, worktrees, `.env*`, key and certificate files. Never use `git add -f` to override it.
2. `scripts/check.sh` scans the staged diff for local paths, personal e-mail addresses and private keys and blocks the commit (WORKFLOW 4.3.2). CI runs a secret scan and the same privacy scan (QA-STANDARDS section 4).
3. Before every commit and PR, review `git diff --staged` for the items above, including logs and pasted command output. Scrub raw output and error messages before putting them in an issue or PR.
4. Git author identity: AI commits use the maintainer's configured e-mail by design (WORKFLOW 4.3.1); if the maintainer does not want a personal address public, configure GitHub's `noreply` address as `user.email`.

**If something private was committed or posted:** stop, tell the maintainer, do not push (or, if already pushed, do not make it worse by further pushes of the same history). Removing it from history and **rotating any exposed secret first** is the maintainer's decision. A secret that was ever pushed is treated as compromised.

## Handling by maintainers and AI agents

- Fixes for private reports are developed in a GitHub private security advisory fork (not in public branches or PRs) and released through the hotfix flow in `docs/WORKFLOW.md` (WORKFLOW 6); if nothing is released yet, they are fixed in the normal flow once the maintainer says disclosure is safe.
- AI agents must never open public issues, PRs, commits or comments that describe an unfixed vulnerability, and never include exploit details in commit messages or changelog before the fix is released. If an agent discovers a possible vulnerability, it stops and tells the maintainer.
- Secrets that may have leaked are rotated first, before any other remediation.

## Security design references

- Threat model and guarantees: design doc sections 1.2 and 1.3 (`docs/brainstorm/zero_trust_ai_sandbox.md`)
- Security measures: design doc part 3
- Invariants and architecture rules: [architecture/principles.md](architecture/principles.md), decisions in [architecture/decisions/](architecture/decisions/README.md)
- Test and review requirements for security-sensitive code: `docs/QA-STANDARDS.md`
