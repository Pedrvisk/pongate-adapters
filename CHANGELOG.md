# Changelog

## [Unreleased]

## [0.1.0] - 2026-12-24

- HTTP: native `<http>` blocks with destination grants, HTTPS vault authentication, request deadlines, status and error handling, JSON, XML and SOAP faults.

## [0.3.0] - 2026-12-24

- SSH and Telnet use vault enable passwords on Pongate 1.6. SSH also supports OpenSSH keys with optional passphrases. Inline logins replace vault logins.

## [0.2.0] - 2026-12-24

- SSH and Telnet: accept a single-line `enable_password` with vault or inline logins. Changing or removing it opens a new session.
