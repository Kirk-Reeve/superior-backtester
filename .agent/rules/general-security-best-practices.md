---
trigger: always_on
globs: *.rs
---

# Security Best Practices

This document outlines security best practices to be followed by all agents.

## 1. Input Validation

All external input from users, APIs, or other services **must** be validated.

- **DO** validate for type, length, format, and range.
- **DO NOT** trust any data from external sources.

## 2. Parameterized Queries

To prevent SQL injection, all database queries **must** use parameterized statements or prepared statements.

- **NEVER** use string concatenation to build queries with user input.
- **DO** use an ORM or query builder that handles this automatically.

## 3. Authentication and Password Management

- **DO** use strong, well-vetted authentication libraries.
- **DO NOT** implement authentication from scratch.
- **DO** hash and salt passwords using a strong, adaptive hashing algorithm (e.g., Argon2, scrypt, bcrypt).
- **NEVER** store passwords in plain text.
- **DO** implement account lockout policies after multiple failed login attempts.

## 4. Access Control

- **DO** enforce the principle of least privilege. Users and services should only have the minimum level of access necessary.
- **DO** check for authorization for every request that accesses a protected resource.

## 5. Dependency Management

- **DO** regularly scan for vulnerabilities in third-party libraries using tools like `cargo audit`.
- **DO** keep dependencies up-to-date.
- **DO** use a private registry for sensitive internal packages.

## 6. Error Handling and Logging

- **DO NOT** expose sensitive information like stack traces, database dumps, or private keys in error messages.
- **DO** log security-relevant events like logins, failed logins, and access control failures.
- **DO** sanitize log data to prevent log injection attacks.

## 7. Protection Against Cross-Site Scripting (XSS)

- **DO** encode all output that is rendered in a web page.
- **DO** use a templating engine that provides automatic output encoding.
- **DO** implement a Content Security Policy (CSP).

## 8. Protection Against Cross-Site Request Forgery (CSRF)

- **DO** use anti-CSRF tokens for all state-changing requests.
- **DO** set the `SameSite` attribute on session cookies.

## 9. Secure Headers

- **DO** use security-related HTTP headers like `Strict-Transport-Security` (HSTS), `X-Content-Type-Options`, `X-Frame-Options`, and `Content-Security-Policy`.

## 10. Secrets Management

- **NEVER** hardcode secrets like API keys, database credentials, or encryption keys in the source code.
- **DO** use a secrets management solution like environment variables loaded from a secure source.
- **DO** add configuration files containing secrets to `.gitignore`.
