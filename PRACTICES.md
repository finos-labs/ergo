# Writing policies well

This page gives advice on writing Ergo policies that are easy to read and easy to trust. It starts with examples, because a policy is easiest to get right when you write what it must say before you write it. Then it covers how to name what you check and how to look values up. The [reference](REFERENCE.md) says what every field and operator does. This page says which one to pick, and shows what Ergo prints for each choice.

- [Start from examples](#start-from-examples-experimental)
- [Name what you check](#name-what-you-check)
- [Lookups with `named by`](#lookups-with-named-by)

## Start from examples (experimental)

Examples come first because they say what the policy must do, in words that a control owner can read before any policy exists. They also guard the policy: when a later change breaks a decision, an example fails at once, and you don't find out from a report that nobody reads.

An example is an input and the verdict you expect for it, written in the words a report uses, like `deployment d2 fails scan_complete`. A policy carries its examples under `tests`, and `ergo test` runs them, from 0.5.0 of the `ergo` command. [The reference](REFERENCE.md#examples) has the form of an example, and [the `ergo` page](CLI.md#test-a-policy-with-examples-experimental) shows more of what `ergo test` prints, including `--vary`, which runs each input again with changes that must not matter, like a list in another order. The work goes in three steps:

1. Red: write an example first. The example fails, because the policy doesn't say that yet.
2. Green: change the policy until the example passes.
3. Refactor: change how the policy reads, not what it decides, and keep the examples green.

The running example is a requirement: a deployment passes when its scan from `trivy` is complete. Each deployment has `scans`, an object with one entry for each tool. There are three deployments: `d1` has a complete scan from `trivy`, `d2` has a scan that failed, and `d3` has no scan from `trivy`, only one from `grype`. The policy is in `scans.ergo.yaml`. Give a policy a name that says what it is for, and not `policy.yaml`.

### Red: write the example and see it fail

Here the first try at the check is wrong on purpose, because it forgets the tool name:

<!-- ergo-run: practices-red,practices-green,practices-refactor,practices-params-red,practices-params-green role=file path=scans.ergo.yaml normalise=ergo_spec -->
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
      scan_complete: scans.status is "COMPLETE"

tests:
  examples:
    - name: only a complete scan from trivy passes
      input:
        deployments:
          - {id: d1, scans: {trivy: {status: COMPLETE}}}
          - {id: d2, scans: {trivy: {status: FAILED}}}
          - {id: d3, scans: {grype: {status: COMPLETE}}}
      outcome:
        - scanned:
            - deployment d1 passes scan_complete
            - deployment d2 fails scan_complete
            - deployment d3 fails scan_complete
```

<!-- ergo-run: practices-red role=command run=`code=0; ergo test scans.ergo.yaml || code=$?; test $code -eq 1` -->

`ergo test scans.ergo.yaml` prints, and exits 1:

<!-- ergo-run: practices-red role=output -->
```
failed: only a complete scan from trivy passes
  the report says deployment d1 fails scan_complete with cause absent because scans.status is missing
  expected:
    - scanned:
        - deployment d1 passes scan_complete
        - deployment d2 fails scan_complete
        - deployment d3 fails scan_complete
  actual:
    - scanned:
        - deployment d1 fails scan_complete because scans.status is missing
        - deployment d2 fails scan_complete
        - deployment d3 fails scan_complete
1 example: 0 passed, 1 failed
```

The `failed` line is the example. Under it, Ergo says what the report says that the example doesn't, then prints the lines the example expected and the lines the report has. `d1` fails because `scans.status` is missing: the status is one step down, under `trivy`.

### Green: make it pass

Name the tool in the check:

```yaml
      scan_complete: scans.trivy.status is "COMPLETE"
```

<!-- ergo-run: practices-green role=command run=`sed -i.bak 's|scans.status is|scans.trivy.status is|' scans.ergo.yaml; code=0; ergo test scans.ergo.yaml || code=$?; test $code -eq 0` -->

`ergo test scans.ergo.yaml` prints, and exits 0:

<!-- ergo-run: practices-green role=output -->
```
passed: only a complete scan from trivy passes
1 example: 1 passed, 0 failed
```

The three deployments pass, fail and fail for the reason you wrote down, so the example is true of the policy.

### What the examples give you

- They say what the policy means, in a form that a reader who doesn't write policies can check. Read the outcome lines to the person who owns the requirement and ask if they say what was meant.
- They keep it that way. If a later change makes `d2` pass, the example fails and `ergo test` exits 1.
- Write the pass, the fail and the edge, like `d1`, `d2` and `d3`. The edge is the input that is easy to forget: a missing value, an empty list or a value at the limit. Give each example a name that says what it shows, so a failed line tells you what broke.
- When every example passes, `ergo test` also lists each check that no example shows passing, or none shows failing, as `missing`, and exits 1 for it.

## Name what you check

Once the examples are green, change the policy and run them again. This is the refactor step, and it changes how the policy reads, never what it decides. A check reads best when it says one thing about one value, so first say where the value is, then say what it must be. Ergo gives you three places to say where:

- A part gives one value for each subject, like the scan of a deployment.
- A `for` line gives a value that depends on the item it is about, like the limit for a severity.
- A subject, or a child subject, gives a list to go through, with one row for each item.

In the running example, `scans.trivy.status` says where the value is and what it must be in one go. Give `scans.trivy` a name with `has`, and the check reads like the requirement:

```yaml
    has:
      scan: scans.trivy
...
      scan_complete: scan.status is "COMPLETE"
```

<!-- ergo-run: practices-refactor role=command run=`sed -i.bak 's|scans.status is|scans.trivy.status is|' scans.ergo.yaml; perl -pi -e 's|scans\.trivy\.status is|scan.status is|; $_ .= "    has:\n      scan: scans.trivy\n" if /^    identified_by/' scans.ergo.yaml; code=0; ergo test scans.ergo.yaml || code=$?; test $code -eq 0` -->

`ergo test scans.ergo.yaml` prints, and exits 0:

<!-- ergo-run: practices-refactor role=output -->
```
passed: only a complete scan from trivy passes
1 example: 1 passed, 0 failed
```

The output is the same as before, so the examples say the policy still means the same. The next sections cover the first two places, and the lookups that both of them use.

## Lookups with `named by`

`named by` is the word for a lookup: `scans named by $params.scanner` finds the entry of `scans` whose key is the text in `$params.scanner`.

The loop works the same way for a new need. Say the tool should not be fixed to `trivy` but come from the params, so a team can change it without changing the policy. Add an example with its own `params` at the end of the file, and keep the old policy:

<!-- ergo-run: practices-params-red role=file path=extra.yaml -->
```yaml
    - name: the scanner comes from the params
      params: {tools: {scan: grype}}
      input:
        deployments:
          - {id: d1, scans: {trivy: {status: COMPLETE}}}
          - {id: d3, scans: {grype: {status: COMPLETE}}}
      outcome:
        - scanned:
            - deployment d1 fails scan_complete
            - deployment d3 passes scan_complete
```

<!-- ergo-run: practices-params-red role=command run=`sed -i.bak 's|scans.status is|scans.trivy.status is|' scans.ergo.yaml; perl -pi -e 's|scans\.trivy\.status is|scan.status is|; $_ .= "    has:\n      scan: scans.trivy\n" if /^    identified_by/' scans.ergo.yaml; cat extra.yaml >> scans.ergo.yaml; code=0; ergo test scans.ergo.yaml || code=$?; test $code -eq 1` -->

`ergo test scans.ergo.yaml` prints, and exits 1:

<!-- ergo-run: practices-params-red role=output -->
```
passed: only a complete scan from trivy passes
failed: the scanner comes from the params
  the report says deployment d1 passes scan_complete
    scan.status is "COMPLETE"
  the report says deployment d3 fails scan_complete with cause absent because scan.status is missing
  expected:
    - scanned:
        - deployment d1 fails scan_complete
        - deployment d3 passes scan_complete
  actual:
    - scanned:
        - deployment d1 passes scan_complete
        - deployment d3 fails scan_complete because scan.status is missing
2 examples: 1 passed, 1 failed
```

The first example still passes, and the second fails the way you expected it to: with `grype` as the scanner, `d1` must fail and `d3` must pass, but the policy still reads `trivy`. Now give the part a lookup, and set `tests.params` for the examples that set no params of their own:

```yaml
    has:
      scan: scans named by $params.tools.scan
...
tests:
  params: {tools: {scan: trivy}}
```

<!-- ergo-run: practices-params-green role=file path=extra.yaml -->
```yaml
    - name: the scanner comes from the params
      params: {tools: {scan: grype}}
      input:
        deployments:
          - {id: d1, scans: {trivy: {status: COMPLETE}}}
          - {id: d3, scans: {grype: {status: COMPLETE}}}
      outcome:
        - scanned:
            - deployment d1 fails scan_complete
            - deployment d3 passes scan_complete
```

<!-- ergo-run: practices-params-green role=command run=`sed -i.bak 's|scans.status is|scans.trivy.status is|' scans.ergo.yaml; perl -pi -e 's|scans\.trivy\.status is|scan.status is|; $_ .= "    has:\n      scan: scans named by \$params.tools.scan\n" if /^    identified_by/; $_ .= "  params: {tools: {scan: trivy}}\n" if /^tests:/' scans.ergo.yaml; cat extra.yaml >> scans.ergo.yaml; code=0; ergo test scans.ergo.yaml || code=$?; test $code -eq 0` -->

`ergo test scans.ergo.yaml` prints, and exits 0:

<!-- ergo-run: practices-params-green role=output -->
```
passed: only a complete scan from trivy passes
passed: the scanner comes from the params
2 examples: 2 passed, 0 failed
```

From here the examples run `ergo.rego` with `opa`, and the sections above ran `ergo test`. The two engines give the same verdicts and causes, but the message text can differ in places, and these outputs come from `ergo.rego`. The sections below show the report for each kind of lookup, and what happens when the key is wrong.

### A part gives one value for each subject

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

and this `scans.ergo.yaml`:

<!-- ergo-run: practices-part role=file path=scans.ergo.yaml normalise=ergo_spec -->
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
opa eval -d ergo.rego -d scans.ergo.yaml -d params.json -i input.json --format raw \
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

### A lookup with a key that changes for each subject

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

<!-- ergo-run: practices-for role=file path=vulns.ergo.yaml normalise=ergo_spec -->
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
opa eval -d ergo.rego -d vulns.ergo.yaml -d params.json -i input.json --format raw \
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
- A lookup names one value, so it takes no `whose` and no `if any`. It can also be the second item of the `for` line, as the next section shows. [The `for` line](REFERENCE.md#checks) in the reference says the rest.

### A key of more than one name, and a lookup after the first

A key can be a path of more than one name, like `settings.tool`. Its first name means what the first name of any path means in that place: a field of the subject, a parent subject, a part's alias, a `for` alias (a lookup's alias too), `$params` or `$input`. Each name after it is a field of what the one before holds. A `for` line can also have a second lookup, and its key can read the alias of the first item. Ergo reads the lookup once for each value its key reads from that alias.

Here each deployment says in `settings.tool` which scan counts, and the age that is allowed depends on the level of that scan. With this `input.json`:

<!-- ergo-run: practices-later role=file path=input.json -->
```json
{"deployments": [
  {"id": "d1", "settings": {"tool": "trivy"}, "scans": {"trivy": {"level": "high", "age_days": 3}, "grype": {"level": "high", "age_days": 9}}},
  {"id": "d2", "settings": {"tool": "grype"}, "scans": {"trivy": {"level": "high", "age_days": 3}, "grype": {"level": "high", "age_days": 9}}},
  {"id": "d3", "settings": {"tool": "snyk"}, "scans": {"trivy": {"level": "high", "age_days": 3}}},
  {"id": "d4", "settings": {"tool": "trivy"}, "scans": {"trivy": {"level": "low", "age_days": 1}}}
]}
```

this `params.json`:

<!-- ergo-run: practices-later role=file path=params.json -->
```json
{"max_age": {"high": 5}}
```

and this `scans.ergo.yaml`:

<!-- ergo-run: practices-later role=file path=scans.ergo.yaml normalise=ergo_spec -->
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
      scan_fresh:
        for: scans named by settings.tool as scan, $params.max_age named by scan.level as max
        assert: scan.age_days is at most max
```

this command:

<!-- ergo-run: practices-later role=command -->
```sh
opa eval -d ergo.rego -d scans.ergo.yaml -d params.json -i input.json --format raw \
  '[{"id": r.subject.id, "cause": r.cause, "message": object.get(r, "message", null)} |
    some r in data.ergo.report(input, object.filter(data, ["ergo_spec", "subjects", "requirements"]), {"max_age": data.max_age}).results
    r.check == "scan_fresh"]'
```

prints:

<!-- ergo-run: practices-later role=output -->
```json
[{"cause":"satisfied","id":"d1","message":null},{"cause":"value","id":"d2","message":"scan.age_days is 9, and max is 5"},{"cause":"absent","id":"d3","message":"scans named by settings.tool is missing"},{"cause":"absent","id":"d4","message":"$params.max_age named by scan.level is missing"}]
```

- `d1` passes: its scan from `trivy` is 3 days old, and the limit for `high` is 5.
- `d2` fails as `value`: its tool is `grype`, whose scan is 9 days old.
- `d3` fails as `absent`, because it has no scan from `snyk`, so there is no `scan` to read.
- `d4` fails as `absent`, because the params give no limit for `low`. A scan with no limit never passes by accident.
- The second lookup finds one value for each scan, so it takes a name too: `max` is its alias, and the check reads that.
- A key that is the same for every item, like `$params.b`, is read once, before the first item. A key that reads `scan` is read for each scan.

### What happens when the key is wrong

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

<!-- ergo-run: practices-bad-key role=file path=scans.ergo.yaml normalise=ergo_spec -->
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
opa eval -d ergo.rego -d scans.ergo.yaml -d params.json -i input.json --format raw \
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

<!-- ergo-run: practices-for-bad role=file path=vulns.ergo.yaml normalise=ergo_spec -->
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
  opa eval -d ergo.rego -d vulns.ergo.yaml -i input.json --format raw \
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

### Brackets with a key are written wrong

Brackets with a key in them, like `scans[$params.tools.scan]`, are another way to write `named by`, and a lookup ends its path in both. So a step after them, like `scans[$params.tools.scan].status`, is written wrong, and Ergo doesn't guess what you meant. The `$well_formed` row of the requirement fails, so the requirement is not met, and its message says what to do: name the lookup as a part, or on a `for` line, and read the field of that.

<!-- ergo-run: practices-brackets role=file path=input.json -->
```json
{"deployments": [{"id": "d1", "scans": {"trivy": {"status": "COMPLETE"}}}]}
```

<!-- ergo-run: practices-brackets role=file path=params.json -->
```json
{"tools": {"scan": "trivy"}}
```

<!-- ergo-run: practices-brackets role=file path=scans.ergo.yaml normalise=ergo_spec -->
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
opa eval -d ergo.rego -d scans.ergo.yaml -d params.json -i input.json --format raw \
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
