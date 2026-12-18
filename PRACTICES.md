# Writing policies well

This page gives advice on writing a policy that is easy to read and easy to trust. The [reference](REFERENCE.md) says what every field and operator does. This page says which one to pick, and shows the report each choice gives, as `ergo.rego` prints it.

- [Name what you check, then check it](#name-what-you-check-then-check-it)
- [A part gives one value for each subject](#a-part-gives-one-value-for-each-subject)
- [A lookup with a key that changes for each subject](#a-lookup-with-a-key-that-changes-for-each-subject)
- [What happens when the key is wrong](#what-happens-when-the-key-is-wrong)
- [Brackets with a key are written wrong](#brackets-with-a-key-are-written-wrong)

## Name what you check, then check it

A check reads best when it says one thing about one value. So first say where the value is, then say what it must be. Ergo gives you three places to say where:

- A part gives one value for each subject, like the scan of a deployment.
- A `for` line gives a value that depends on the item it is about, like the limit for a severity.
- A subject, or a child subject, gives a list to go through, with one row for each item.

This section covers the first two, and the lookups that both of them use. `named by` is the word for a lookup: `scans named by $params.scanner` finds the entry of `scans` whose key is the text in `$params.scanner`.

## A part gives one value for each subject

Use a part when every subject needs the same lookup and your checks read what it finds. The part names the lookup once, and each check reads a field of it. With this `input.json`:

<!-- ergo-run: practices-part role=file path=input.json -->
```json
{"deployments": [
  {"id": "d1", "scans": {"trivy": {"status": "COMPLETE"}}},
  {"id": "d2", "scans": {"trivy": {"status": "FAILED"}}},
  {"id": "d3", "scans": {"grype": {"status": "COMPLETE"}}}
]}
```

this `params.json`:

<!-- ergo-run: practices-part role=file path=params.json -->
```json
{"tools": {"scan": "trivy"}}
```

and this `policy.yaml`:

<!-- ergo-run: practices-part role=file path=policy.yaml normalise=ergo_spec -->
```yaml
ergo_spec: v0.10-dev
subjects:
  deployment:
    from: deployments
    identified_by: id
    has:
      scan: scans named by $params.tools.scan
requirements:
  scanned:
    subject: deployment
    checks:
      scan_complete: scan.status is "COMPLETE"
```

this command:

<!-- ergo-run: practices-part role=command -->
```sh
opa eval -d ergo.rego -d policy.yaml -d params.json -i input.json --format raw \
  '[{"id": r.subject.id, "cause": r.cause, "message": object.get(r, "message", null)} |
    some r in data.ergo.report(input, object.filter(data, ["ergo_spec", "subjects", "requirements"]), {"tools": data.tools}).results
    r.check == "scan_complete"]'
```

prints:

<!-- ergo-run: practices-part role=output -->
```json
[{"cause":"satisfied","id":"d1","message":null},{"cause":"value","id":"d2","message":"scan.status is \"FAILED\", and $params.tools.scan is \"trivy\""},{"cause":"absent","id":"d3","message":"scan.status is missing"}]
```

- `d1` passes. `d2` fails as `value`, and in `ergo.rego` its message names the key it used. `d3` has no scan from `trivy`, so it fails as `absent`.
- The key is everything written after `named by`, up to the end of the path. Here it is `$params.tools.scan`, so Ergo reads `$params.tools.scan`, finds `"trivy"`, and looks for that key in `scans`.
- Nothing can follow a lookup. `scans named by $params.tools.scan.status` doesn't read the field `status` of the scan. It reads the key that `$params.tools.scan.status` holds.
- To read a field of what a lookup finds, give the lookup a name with `has`, as the policy does, and read the field of that name: `scan.status`.
- A part's key starts at `$params` or `$input`. A key that depends on each subject is the next section.

## A lookup with a key that changes for each subject

Sometimes the key is a field of the item you check, like a limit that depends on the severity of each finding. A part can't do that, because its key starts at `$params` or `$input`. Write a `for` line that starts with the lookup instead. The line gives the one value the lookup finds a name, called an alias, and the check reads fields of that alias.

<!-- ergo-run: practices-for role=file path=input.json -->
```json
{"vulns": [
  {"id": "v-1", "severity": "high", "age_days": 3},
  {"id": "v-2", "severity": "critical", "age_days": 2},
  {"id": "v-3", "severity": "unknown", "age_days": 0}
]}
```

<!-- ergo-run: practices-for role=file path=params.json -->
```json
{"limits": {"critical": {"days": 1}, "high": {"days": 5}}}
```

<!-- ergo-run: practices-for role=file path=policy.yaml normalise=ergo_spec -->
```yaml
ergo_spec: v0.10-dev
subjects:
  vuln:
    from: vulns
    identified_by: id
requirements:
  fixed_in_time:
    subject: vuln
    checks:
      within_limit:
        for: $params.limits named by severity as limit
        assert: age_days is at most limit.days
```

<!-- ergo-run: practices-for role=command -->
```sh
opa eval -d ergo.rego -d policy.yaml -d params.json -i input.json --format raw \
  '[{"id": r.subject.id, "cause": r.cause, "message": object.get(r, "message", null)} |
    some r in data.ergo.report(input, object.filter(data, ["ergo_spec", "subjects", "requirements"]), {"limits": data.limits}).results
    r.check == "within_limit"]'
```

prints:

<!-- ergo-run: practices-for role=output -->
```json
[{"cause":"satisfied","id":"v-1","message":null},{"cause":"value","id":"v-2","message":"age_days is 2, and limit.days is 1"},{"cause":"absent","id":"v-3","message":"$params.limits named by severity is missing"}]
```

- `v-1` passes: its severity is `high`, the limit for `high` is 5 days, and its age is 3.
- `v-2` fails as `value`: the limit for `critical` is 1 day, and its age is 2.
- `v-3` fails as `absent`, because the limits have no entry for `unknown`. A finding with no limit never passes by accident.
- The lookup must be the first item of the `for` line, and it names one value, so it takes no `whose` and no `if any`. [The `for` line](REFERENCE.md#checks) in the reference says the rest.

## What happens when the key is wrong

A lookup that can't be read fails the check, and a check never passes because of it. With the policy of the first example, `scans named by $params.tools.scan`, the cause depends on what the key is:

| The key `$params.tools.scan`         | The check fails as | Why                             |
|--------------------------------------|--------------------|---------------------------------|
| holds text that `scans` has          | `value`, or passes | The lookup found an entry       |
| holds text that `scans` doesn't have | `absent`           | There is nothing under that key |
| is missing from the params           | `absent`           | There is no key to look up      |
| is `null`                            | `null`             | There is no key to look up      |
| holds a number, a list or an object  | `unusable`         | A key has to be text            |

With `{"tools": {"scan": 3}}` as `params.json`, the same policy and input give:

<!-- ergo-run: practices-bad-key role=file path=params.json -->
```json
{"tools": {"scan": 3}}
```

<!-- ergo-run: practices-bad-key role=file path=input.json -->
```json
{"deployments": [{"id": "d1", "scans": {"trivy": {"status": "COMPLETE"}}}]}
```

<!-- ergo-run: practices-bad-key role=file path=policy.yaml normalise=ergo_spec -->
```yaml
ergo_spec: v0.10-dev
subjects:
  deployment:
    from: deployments
    identified_by: id
    has:
      scan: scans named by $params.tools.scan
requirements:
  scanned:
    subject: deployment
    checks:
      scan_complete: scan.status is "COMPLETE"
```

<!-- ergo-run: practices-bad-key role=command -->
```sh
opa eval -d ergo.rego -d policy.yaml -d params.json -i input.json --format raw \
  '[{"id": r.subject.id, "cause": r.cause, "message": object.get(r, "message", null)} |
    some r in data.ergo.report(input, object.filter(data, ["ergo_spec", "subjects", "requirements"]), {"tools": data.tools}).results
    r.check == "scan_complete"]'
```

<!-- ergo-run: practices-bad-key role=output -->
```json
[{"cause":"unusable","id":"d1","message":"$params.tools.scan is 3, which isn't text"}]
```

The cause is the same in the Rego engine and the Rust engine, and so is the verdict. The text of the message is not: the outputs on this page come from `ergo.rego`, which names the key it used, like `$params.tools.scan is 3, which isn't text`, so you know to fix the params and not the policy. The Rust engine gives a shorter message today, like `scan.status is missing`. The same causes hold for the lookup on a `for` line: a key that is missing, `null` or not text fails the check, and so does a lookup that finds nothing.

The lookup on a `for` line reads `$params.limits` first, so the whole object can be wrong too. With the policy and the input of the `for` example (the findings `v-1` and `v-2`), and the params `{}`, then `{"limits": [1]}`, this command:

<!-- ergo-run: practices-for-bad role=file path=input.json -->
```json
{"vulns": [
  {"id": "v-1", "severity": "high", "age_days": 3},
  {"id": "v-2", "severity": "critical", "age_days": 2}
]}
```

<!-- ergo-run: practices-for-bad role=file path=policy.yaml normalise=ergo_spec -->
```yaml
ergo_spec: v0.10-dev
subjects:
  vuln:
    from: vulns
    identified_by: id
requirements:
  fixed_in_time:
    subject: vuln
    checks:
      within_limit:
        for: $params.limits named by severity as limit
        assert: age_days is at most limit.days
```

<!-- ergo-run: practices-for-bad role=command -->
```sh
for p in '{}' '{"limits": [1]}'; do
  opa eval -d ergo.rego -d policy.yaml -i input.json --format raw \
    "[{\"id\": r.subject.id, \"cause\": r.cause, \"message\": object.get(r, \"message\", null)} |
      some r in data.ergo.report(input, object.filter(data, [\"ergo_spec\", \"subjects\", \"requirements\"]), $p).results
      r.check == \"within_limit\"]"
  echo
done
```

prints, from `ergo.rego`:

<!-- ergo-run: practices-for-bad role=output -->
```json
[{"cause":"absent","id":"v-1","message":"$params.limits named by severity is missing"},{"cause":"absent","id":"v-2","message":"$params.limits named by severity is missing"}]

[{"cause":"unusable","id":"v-1","message":"$params.limits is [1], which isn't an object"},{"cause":"unusable","id":"v-2","message":"$params.limits is [1], which isn't an object"}]

```

Every subject fails, and none passes. With no `limits`, the cause is `absent`, and with a value that isn't an object, like `[1]` or `"x"`, it is `unusable`. Both engines give these causes and messages.

## Brackets with a key are written wrong

Brackets with a key in them, like `scans[$params.tools.scan]`, are another way to write `named by`, and a lookup ends its path in both. So a step after them, like `scans[$params.tools.scan].status`, is written wrong, and Ergo doesn't guess what you meant. The `$well_formed` row of the requirement fails, so the requirement is not met, and its message says what to do: name the lookup as a part, or on a `for` line, and read the field of that.

<!-- ergo-run: practices-brackets role=file path=input.json -->
```json
{"deployments": [{"id": "d1", "scans": {"trivy": {"status": "COMPLETE"}}}]}
```

<!-- ergo-run: practices-brackets role=file path=params.json -->
```json
{"tools": {"scan": "trivy"}}
```

<!-- ergo-run: practices-brackets role=file path=policy.yaml normalise=ergo_spec -->
```yaml
ergo_spec: v0.10-dev
subjects:
  deployment:
    from: deployments
    identified_by: id
requirements:
  scanned:
    subject: deployment
    checks:
      scan_complete: scans[$params.tools.scan].status is "COMPLETE"
```

<!-- ergo-run: practices-brackets role=command -->
```sh
opa eval -d ergo.rego -d policy.yaml -d params.json -i input.json --format raw \
  '[r.message |
    some r in data.ergo.report(input, object.filter(data, ["ergo_spec", "subjects", "requirements"]), {"tools": data.tools}).results
    r.check == "$well_formed"
    not r.passed]'
```

prints:

<!-- ergo-run: practices-brackets role=output -->
```json
["checks.scan_complete: scans[$params.tools.scan].status: nothing can follow [$params.tools.scan], which looks up a key: name the lookup as a part or on a for line"]
```

Two other forms of the same mistake get the same kind of message. A key that holds another `named by`, like `m named by $params.a named by $params.b`, is written wrong too, and the message says to name the first lookup on a `for` line. A lookup on a `for` line written in brackets, like `for: scans[$params.k] as s`, is written wrong with a message that says to write `named by`. A written position or key in brackets, like `xs[1].k` or `r["k"].x`, is not a lookup and keeps working.
