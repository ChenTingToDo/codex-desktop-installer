# Security Policy

## Scope

This project is a third-party installer helper for the official OpenAI Windows desktop app. It downloads the MSIX package from the official OpenAI distribution host and delegates package validation and installation to Windows AppX deployment.

## Reporting a vulnerability

Do not publish exploit details in a public issue. Contact the repository maintainer privately through the GitHub profile and include:

- A description of the issue and its potential impact.
- Reproduction steps.
- Affected version or commit.

## Security design

- No account sign-in, passwords, cookies, API keys, or tokens are requested.
- The installer does not patch or repackage the official MSIX.
- The installer does not disable Windows security controls or change PowerShell execution policy.
- Downloads use HTTPS and the Windows package deployment mechanism validates the package signature.
