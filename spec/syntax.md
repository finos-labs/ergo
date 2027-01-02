# How a policy is written

Draft 0.3. This file says how a policy is written: its sections and fields, its parts, the sentences its checks and `from` lines are written as, what counts as written wrong, and how the report names paths and shows the checks Ergo adds. What a check means once it's read is in [semantics.md](semantics.md).

[`policy/schema.json`](policy/schema.json) describes a policy as a JSON Schema, [`sentences.abnf`](sentences.abnf) is the grammar of the sentences, [`sentences-corpus.md`](sentences-corpus.md) has every real check written as one, and [`sentences-findings.md`](sentences-findings.md) what writing them found. The forms of a sentence no implementation runs yet are listed in [OPEN.md](OPEN.md#sentences-the-spec-doesnt-say-enough-about-yet).

## Policies

**[policy.shape]** A policy MUST be read as an object with these fields, and each subject definition and each requirement with these:

| Where         | Fields                                                                  |
| ------------- | ----------------------------------------------------------------------- |
| the policy    | `ergo_spec`, `subjects`, `requirements`, `description`, `meta`, `tests` |
| a subject     | `from`, `identified_by`, `has`, `description`                           |
| a requirement | `subject`, `checks`, `require`, `min_subjects`, `description`, `meta`   |

`subjects` maps each subject's name to its definition, and `requirements` maps each requirement's name to its definition. A requirement's `subject` is the name of an entry in `subjects`, and each check in its `checks` is a sentence, a list of them under `assert`, or an `any_of` of them.

Follows from:

- [policy.version](#policies): `ergo_spec`, the version of the spec the policy is written for.
- [policy.unknown_fields](#policies), [policy.old_fields](#policies): a field a level doesn't take is written wrong.
- [subjects.sentence](semantics.md#requirements): `from` is a `from` line, and `identified_by` a path or one of the forms.
- [ids.source](semantics.md#ids), [subjects.no_from](semantics.md#requirements): a subject that reads its own items needs `identified_by`, so a definition that is `null` is written wrong.
- [sentence.check](#the-shape-of-a-sentence), [sentence.any_of](#the-shape-of-a-sentence): how a check is written.
- [examples.shape](#examples): what `tests` holds.
- [written_wrong.subject](#written-wrong): a `subject` that isn't in `subjects`.

**[policy.version]** A policy names the version of the spec it's written for in `ergo_spec`, at its top, like `ergo_spec: v0.10-dev`, and an engine follows one version. A version is a `v`, a number, a dot and a number, and optionally `-dev`, like `v0.5`. A policy whose `ergo_spec` is missing, `null`, not a string, not a version, or not the version the engine follows MUST be written wrong, so the `$well_formed` row of every requirement fails, with an input named `policy ergo_spec`. In YAML, `ergo_spec: 0.1` is a number, so it is not a string. The problem MUST be, where `<version>` is the version the engine follows:

- missing or `null`: `missing: write the spec version, like "<version>"`
- not a string: `not a string`
- a string that isn't a version: `not a version <ergo_spec>`, like `not a version V0.1`
- another version: `unsupported version <ergo_spec>, expected <version>`

Follows from:

- [written_wrong.row](#written-wrong): where `policy ergo_spec` sits among the inputs of the row.
- [Versions](README.md#versions): the spec has one version, for the policy, the report and what one means for the other.

**[policy.no_requirements]** A policy with no requirement, because `requirements` is missing, `null`, not an object, a list included, or empty, MUST get a requirement of Ergo's own, `$policy`. Its entry MUST have `subject` `$policy`, and `total` and `matching` 0, and is otherwise that of a requirement with no `description`, `meta` or `require`. Its one check is `$well_formed`, whose description SHOULD be `The policy is written correctly` and its expression `count(problems) == 0`. Its one row MUST have `$policy` as the `type` and the `id` of its subject, fail with `value`, and list `requirements` and the policy's other problems, like `policy ergo_spec`, sorted by name. The problem of `requirements` MUST be:

- missing or `null`: `missing: write at least one requirement, with its subject and its checks`
- not an object: `not an object: write each requirement's name, with its subject and checks under it`
- empty: `empty: write at least one requirement, with its subject and its checks`

A policy that isn't an object MUST list `policy` with `not an object: write "ergo_spec", "subjects" and "requirements" in it` in place of `requirements`. The report's `subjects` MUST stay empty.

Follows from:

- [report.requirements](semantics.md#statuses): a requirement that writes no `description`, `meta` or `require` has empty text, an empty object and `every`.
- [status](semantics.md#statuses), [report.causes](semantics.md#statuses): a requirement whose `$well_formed` row fails is `not_met`, and its `causes` count that row as `value`.
- [written_wrong.row](#written-wrong): a policy with a requirement lists its own problems on the `$well_formed` row of every requirement.
- [compliant](semantics.md#statuses), [violations](semantics.md#violations): a policy with no requirement is never compliant, and the row is a violation like any row that failed.

**[policy.old_fields]** A requirement with a field it doesn't take, like `from`, `identified_by`, `applies_to` or `subject_type`, MUST be written wrong, and the `$well_formed` row MUST list the field with `unknown field`. So MUST a subject definition with a field it doesn't take, like `applies_to`, `of`, or `id`, the old name for `identified_by`. A check written as an object with `op`, the syntax before 0.1, MUST be written wrong: each field it doesn't take MUST be an `unknown field <name>`, like `unknown field op`, and one with neither `assert` nor `any_of` MUST also be `missing assert: write a sentence`.

Follows from:

- [policy.shape](#policies): the fields a requirement and a subject definition take.
- [written_wrong.row](#written-wrong): the names the row gives a requirement's field and a subject's field.
- [subjects.sentence](semantics.md#requirements): a `from` or an `identified_by` that isn't a string, like a list of steps, is `not a string`.
- [sentence.check](#the-shape-of-a-sentence): the problems of a check written as an object.
- [sentence.print.written_wrong](#printing-the-sentence): the `expression` of such a check is `<missing assert>`.

**[policy.requirement_shape]** A requirement that is `null`, like `approved:` alone in YAML, MUST be read as one with no fields, so it is written wrong with `subject` and `checks` missing. Any other requirement that isn't an object, like `approved: deployments`, MUST be written wrong with `requirement` and `not an object: write "subject" and "checks" under it`. A `checks` or a `has` that is `null` MUST NOT be read as one with no fields.

**[policy.unknown_fields]** Every level of a policy MUST refuse a field it doesn't take, so a typo is never skipped without a word, and anything extra an author wants to keep goes under `meta`. A policy with a top-level field it doesn't take, like `test` in place of `tests`, `Requirements` in place of `requirements`, or `examples` and `example_params`, what `tests.examples` and `tests.params` were called before, MUST be written wrong. The `$well_formed` row of every requirement MUST list each such field as its own input, named `policy`, a space and the field's name, with `unknown field`, like `policy test`. A name that [sentence.path.string](#paths) wouldn't write bare MUST be in double quotes, like `policy "a; b"` or `policy ""`, where a `$` counts as a letter, so `$schema` gives `policy $schema` and `$1` gives `policy $1`. A policy with no requirement MUST list them on the row of `$policy`.

Follows from:

- [policy.shape](#policies): the fields the top level takes.
- [written_wrong.row](#written-wrong): these inputs come last, sorted by name with the policy's other problems, like `policy ergo_spec`.
- [policy.no_requirements](#policies): the row of `$policy`.

## Parts

A subject can have parts, named paths inside itself. What a part means is in [semantics.md](semantics.md#parts), and how a sentence reads one in [Paths](#paths). A subject `round` with two parts, one written as a path and one with its own id:

```yaml
subjects:
  round:
    from: trail
    identified_by: name
    has:
      findings: compliance_status.attestations_statuses.findings.attestation_data
      coverage:
        from: compliance_status.attestations_statuses.coverage-verification
        identified_by: attestation_id
```

**[parts.syntax]** A subject definition MAY have `has`, an object whose keys are the aliases of its parts and whose values are the parts, also when its `from` line narrows another subject. A part is a path in a string, or an object with `from`, a path in a string, and optionally `identified_by`, a path in a string that is read inside the part, and one written another way is written wrong as [parts.written_wrong](#parts) says. A part is written the same way whichever syntax the subject's checks use.

Follows from:

- [parts.written_wrong](#parts): what a `has` or a part written another way gives.
- [report.subjects.parts](semantics.md#statuses): the report shows each part's `from` and `identified_by`.
- [parts.tag](semantics.md#parts): the inputs read through a part are tagged with the id its `identified_by` leads to.

**[parts.path]** A part's path is written as a path in a `from` line is: keys joined by `.`, keys in double quotes, positions, and `named by` a key of `$params` or `$input`, and it MAY start with `field named by` such a key, which reads the subject's field the key names. A key that starts with any other name MUST make the part written wrong with `unknown alias <name>`. The rules of a key hold in it as in a `from` line: [sentence.path.dynamic.nested](#paths) and a step after a reference in brackets ([sentence.path.brackets](#paths)) make the part written wrong. It is a path inside the subject, so a path that starts at `$params` or `$input`, or has `every`, `distinct`, `member of`, `that`, `some`, `sum of`, `count of`, `whose` or `named by each of`, MUST make the part written wrong, as [parts.written_wrong](#parts) says. A part is as often a path to one value as to a whole attestation.

Follows from:

- [sentence.path.string](#paths): how keys are written in a path.
- [parts.written_wrong](#parts): what a path written another way gives.

**[parts.alias]** An alias is a bare word that starts with an ASCII letter or `_` and goes on with ASCII letters, digits, `_` or `-`, and that isn't a word of the grammar, `params` or `input`. Any other alias MUST make the part written wrong with `invalid alias`, but an empty one gives the problem of [names.empty.part](semantics.md#requirements), one with a space or an invisible character at its edge that of [names.edge.problem](semantics.md#requirements), and one that starts with `$` that of [names.dollar](semantics.md#requirements), in place of `invalid alias`. A name always means one thing, so a part's alias MUST NOT be named like:

- a subject of the policy, its own, its parent or any other, which is written wrong with `<alias> can't be an alias: it's a subject's name`.
- a part of a parent or grandparent subject, or a part the subject keeps from a subject it narrows, which is written wrong with `<alias> can't be an alias: it's a part of <subject>`. The part MUST get one problem for each subject that declares it, which names that subject and puts a name that isn't a bare word in double quotes.

A `for` alias in a check follows the same rule.

Follows from:

- [sentence.words](#words-a-field-cant-be-called): the words of the grammar.
- [names.dollar](semantics.md#requirements), [names.empty.part](semantics.md#requirements), [names.edge.problem](semantics.md#requirements): the problem of a name that starts with `$`, is empty, or starts or ends with a space or an invisible character.
- [names.edge.both](semantics.md#requirements): an alias with the problem about `$` and the one about its edge lists both, the edge one first, in place of `invalid alias`.
- [sentence.for.alias](#the-for-line): the same rule for a `for` alias.

**[parts.written_wrong]** A part written wrong MUST make its subject written wrong, so the `$well_formed` row of every requirement that uses the subject fails. The row MUST list each problem under the part's alias, like `subjects.<subject>.has.<alias>`, or under `subjects.<subject>.has` when `has` isn't an object:

- a `has` that isn't an object: `not an object: write each part's name, with its path after it`
- a part that's neither a string nor an object: `not a string or an object`
- an object without `from`: `missing "from": write a path, like "build.number"`
- a field other than `from` and `identified_by`: `unknown field <name>`
- a `from` or `identified_by` that isn't a string: `invalid from` or `invalid identified_by`
- a path that can't be read: `from: <problem>` or `identified_by: <problem>`, with the problems of a path in a `from` line, or `a part is a path: "whose" and "named by each of" can't go in it` and `a part reads inside its subject, so it can't start at $params or $input`
- an alias that isn't one: the problem [parts.alias](#parts) gives

A part written wrong MUST NOT be read as an alias, and the report still lists it.

Follows from:

- [parts.syntax](#parts), [parts.path](#parts), [parts.alias](#parts): how a part is written.
- [written_wrong.row](#written-wrong): how the `$well_formed` row lists a subject's problems.
- [report.subjects.parts](semantics.md#statuses): how the report lists a part written wrong.

## The shape of a sentence

**[sentence.check]** A check in a requirement's `checks` MAY be a sentence, or an object with a sentence or a list of sentences under `assert` and optionally `for`, `description` and `meta`. Each of these MUST be written wrong, with the problem after it:

- an object with `assert` and any other field: `unknown field <name>`
- an `assert` that isn't a string or a list of strings: `invalid assert`
- an empty `assert` list: `empty assert: write at least one sentence`
- an object with neither `assert` nor `any_of`: `missing assert: write a sentence`

A problem with one line of an `assert` list of two or more lines MUST start with the line's number, from 1, like `line 2: unclosed quote at column 6`.

Follows from:

- [sentence.any_of](#the-shape-of-a-sentence): an object with `any_of` in place of `assert`.
- [sentence.for.line](#the-for-line): the `for` line.
- [policy.old_fields](#policies): a check written as an object with neither `assert` nor `any_of`, like one with `op`.
- [written_wrong.row](#written-wrong): how the `$well_formed` row lists a check's problems.
- [report.requirements](semantics.md#statuses): the report's entry for a check has its `description`, its `meta` and its `expression`.
- [value.refs](semantics.md#values): which paths of a check, and of the conditions of a `from` line, are in `$refs`.

**[sentence.line]** A check, a filter and one condition of a `whose` are each one line, and each assertion in it MUST be read as a thing, then a phrase, then the phrase's arguments.

Follows from:

- [sentence.forms](#the-shape-of-a-sentence): what the thing is.
- [sentence.assert.and](#the-shape-of-a-sentence): a line with `and` between assertions holds more than one.

**[sentence.forms]** The thing MUST be one of these:

- a path
- `every <path>` or `some <path>`, optionally with `whose` or `that`, and the assertion is about each item the path ends at
- `count of <path>` or `sum of <path>`, optionally with `whose` or `that`, and the assertion is about the number
- one of those two with `distinct` before the path, or with `<field> of <list> whose <conditions>` as its path
- a path, a number, a `count of`, a `sum of` or an elapsed time joined to more terms with `plus`
- `<unit> elapsed from <path> to <path>`, and the assertion is about the number of units between the two times

Follows from:

- [sentence.every.walk](#every-some-and-whose), [sentence.whose.item](#every-some-and-whose): what `every`, `some` and `whose` read.
- [sentence.condition.word](#every-some-and-whose), [sentence.distinct](#every-some-and-whose), [sentence.of.form](#a-field-in-front-of-a-list): what `that`, `distinct` and a field in front of a list read, and where each goes.
- [sentence.derived.count](#derived-values), [sentence.derived.sum](#derived-values), [sentence.derived.plus](#derived-values), [sentence.derived.elapsed](#derived-values): what each number is.
- [sentence.flat](#the-shape-of-a-sentence): a second walk goes on a [`for` line](#the-for-line).

**[sentence.flat]** The grammar is flat, because Rego can't recurse:

- one assertion per sentence
- one `every`, `some`, `count of` or `sum of` per assertion, and only at its start. A second one goes on a `for` line
- `whose` holds one or more conditions joined by `and`, each with its own `whose` or `that`, and never another `every` or `whose`. The `whose` of a subject's `from` line is the one exception: its conditions can also be a one-line `every` or `some`, see [sentence.subject.condition](#subjects). A condition can start with `count of` or `sum of`, like `whose count of findings is at least 1`, but its path has no `whose` of its own
- `and` joins conditions and whole assertions ([sentence.assert.list](#the-shape-of-a-sentence)) and nothing else. An `and` never joins a `whose` to its assertion
- no `or` between assertions or conditions, and no brackets outside a quoted string except the lookups in [sentence.path.brackets](#paths)

A sentence with such an `or`, unlike the one in `is on or after`, or such brackets MUST be written wrong. "Or" is an `any_of` around the sentences, see [sentence.any_of](#the-shape-of-a-sentence), because each option has a name the report can show.

Follows from:

- [sentence.condition.word](#every-some-and-whose): what follows `whose` and `that`, and what an `and` followed by each word, or by a path, does.
- [sentence.written_wrong.slot](#written-wrong): a sentence that doesn't parse is written wrong.

**[sentence.any_of]** A check MAY be an object with `any_of` and optionally `description` and `meta`. `any_of` holds named options, and each option is a sentence or a list of sentences. It MUST read into an [`any_of`](semantics.md#any_of) whose options hold what their sentences read into, one check for each assertion, so an option written `x is 1 and y is 2` holds two. It MUST pass as [any_of.pass](semantics.md#any_of) says, and its cause, as [any_of.cause](semantics.md#any_of) says, MUST take each assertion's own cause, whether it walks a list with `every` or `some` or works out a `count of`. Its row MUST show the paths its assertions read as [any_of.inputs](semantics.md#any_of) says, and a ref MUST work as [any_of.refs](semantics.md#any_of) says.

Follows from:

- [any_of.pass](semantics.md#any_of), [any_of.cause](semantics.md#any_of), [any_of.refs](semantics.md#any_of), [any_of.inputs](semantics.md#any_of): what the `any_of` passes, its cause, its refs and its row's `inputs`.
- [row.parts](semantics.md#what-a-row-shows): a failed row lists in its `failures` each option that failed.

**[sentence.any_of.written_wrong]** Each of these MUST be written wrong, with the problem after it:

- an `any_of` that isn't an object: `invalid any_of`
- an empty one: `empty any_of: write at least one option, a name and then its sentences`
- an empty option: `empty option <name>: write at least one sentence`
- an option that isn't a string or a list of strings: `invalid option <name>`
- any field besides `any_of`, `description` and `meta`, `for` included: `unknown field <name>`

An object with both `assert` and `any_of` MUST be written wrong as a check with `assert` and a field it doesn't take, and its problem SHOULD be `unknown field any_of`. Every problem with a sentence, one that doesn't parse or one like `values of mixed types`, MUST be listed under the check and start with its option's name, then with the line's number, from 1, when the option has more than one line: `option known: line 2: doesn't parse`, `option fast: values of mixed types`.

Follows from:

- [written_wrong.row](#written-wrong): how the `$well_formed` row lists a check's problems.

**[sentence.any_of.expression]** Its `expression` SHOULD be `one of: ` and the options, sorted by name as text and joined with ` | `, each written `<name>(<assertion> and <assertion>)`, like `one of: declared(some licenses.license.id is in $params.allowed_licenses) | known(licenses does not exist and $params.known_package_licenses named by name is in $params.allowed_licenses)`.

Follows from:

- [sentence.assert.list](#the-shape-of-a-sentence): an option's assertions are joined with `and`, as the lines of `assert` are.

**[sentence.assert.list]** `assert` MAY be a list of sentences, or one line with `and` between assertions, and both MUST read the same: into one [`all_of`](semantics.md#all_of) check, with one row for each subject, that holds each assertion in the order written. Its `expression` SHOULD join the lines with ` and `, whichever form was written.

Follows from:

- [sentence.assert.and](#the-shape-of-a-sentence): where each assertion starts reading.
- [all_of.pass](semantics.md#all_of), [all_of.cause](semantics.md#all_of), [all_of.inputs](semantics.md#all_of): what the row passes, its cause and its `inputs`.
- [all_of.failed_assertions](semantics.md#all_of): a failed row lists under `failures` each assertion that failed.

<!-- examples: sentence.assert.list -->

**Examples**

Examples leave out the subject when it is the default one: one subject for each item of a list, identified by `id`. Each example is one check. Only under the rules about a subject, a part, a `for` line, a walk, an `any_of`, list items or messages does it show the subject's `from`, `identified_by` and `has` lines, when the subject isn't the default one, the `has` line of a parent its `from` line names, its `for` line and the names of its `any_of` options.

| Check                                                                                                     | Input                                                     | Result    |
|-----------------------------------------------------------------------------------------------------------|-----------------------------------------------------------|-----------|
| `days elapsed from started to ended is at most 2`<br>`hours elapsed from started to ended is at least 24` | `{"vulns": [{"id": "v1", "started": 0, "ended": 86400}]}` | satisfied |

<!-- end examples -->

**[sentence.assert.and]** An `and` between assertions MUST mean what a new line under `assert` means. A one-line `every` or `some` MUST end at the `and`, and the assertion after it MUST read its names from the subject, or from the `for` names, again. Any assertion MAY start with `every`, `some`, `count of` or `sum of`. The `and` of a `whose` and the `and` of `is between` MUST NOT be read as an `and` between assertions.

Follows from:

- [sentence.resolve.root](#where-a-name-resolves): after an `and` that starts a new assertion, a name resolves from its root.
- [sentence.condition.word](#every-some-and-whose): an `and` followed by `whose` or `that` adds a condition, and one followed by a path starts a new assertion.
- [sentence.phrase.between](#phrases): the `and` between the two bounds.
- [sentence.assert.list](#the-shape-of-a-sentence): the `expression` joins the lines with ` and `, whichever form was written.

## Paths

**[path.steps]** A path MUST be read as a sentence writes it: `$input` starts it at the input, `$params` at the params, and a bare first key at the subject, unless [sentence.path.start](#paths) reads that key as another name first.

Follows from:

- [sentence.path.string](#paths): how the keys of a path are written.
- [sentence.path.start](#paths): which name the first key reads.

<!-- examples: path.steps -->

**Examples**

| Check                          | Input                                            | Result    |
|--------------------------------|--------------------------------------------------|-----------|
| `.a is less than $input.limit` | `{"limit": 5, "things": [{"a": 1, "id": "t1"}]}` | satisfied |

<!-- end examples -->

**[sentence.path.string]** A path is keys joined by `.`, and an engine MUST read it so. A key is written bare when it starts with an ASCII letter or `_` and the rest is ASCII letters, digits, `_` and `-`. Any other key, and any key with a `$` in it, is written as a JSON string in double quotes, which MUST be read as one key, dots included. A row's `inputs` MUST print each key by the same rule, and a message SHOULD, so `$` only ever starts `$params` or `$input`, and a path from a row can be pasted into a policy.

Follows from:

- [sentence.path.start](#paths): what the first key reads.

<!-- examples: sentence.path.string -->

**Examples**

| Check                                        | Input                                                           | Result                                               |
|----------------------------------------------|-----------------------------------------------------------------|------------------------------------------------------|
| `metadata."app.kubernetes.io/name" is "web"` | `{"things": [{"id": "t1", "metadata": {"app": "web"}}]}`        | absent, metadata."app.kubernetes.io/name" is missing |
| `pull-request.state is "OPEN"`               | `{"things": [{"id": "t1", "pull-request": {"state": "OPEN"}}]}` | satisfied                                            |
| `"$schema" is "v1"`                          | `{"things": [{"id": "t1", "$schema": "v1"}]}`                   | satisfied                                            |

<!-- end examples -->

**[sentence.path.start]** Outside three places, the first key of a path MUST be read as the first of these that fits it:

1. `$params` is the params, and `$input` the input.
2. A key written with a dot in front is a field, read where [sentence.resolve.dot](#where-a-name-resolves) says. It is never a word of the grammar, nor a name items 4 and 5 read.
3. Inside a relative clause, a key is what [sentence.resolve.clause](#where-a-name-resolves) says, and a name in double quotes there is a field of the focus, even a word of the grammar.
4. The subject's own name is the subject.
5. An alias given by `as` on a `for` line, a part's alias or a parent subject's name is what it stands for, and shadows a field with the same name, the subject's or an item's.
6. Any other key is a field of the subject.

The three are the field after `sorted by`, a `from` line's path and a part's own path, which the last three rules under Follows from decide. Any other `$<word>` MUST be read as a start is, after `named by` and in brackets too, and MUST make the line written wrong with `unknown name $<word>`, next to any other problem the line has. A line that doesn't parse MUST say so, and not `unknown name`.

Follows from:

- [sentence.path.subject](#paths): what the subject's own name reads.
- [sentence.for.scope](#the-for-line), [parts.shadow](semantics.md#parts), [parts.where](semantics.md#parts): where a `for` alias and a part's alias are read.
- [subjects.chain.parent](semantics.md#requirements): a parent subject's name reads the parent.
- [sentence.words](#words-a-field-cant-be-called): the words of the grammar.
- [sentence.resolve.clause](#where-a-name-resolves): the field after `sorted by` is the item's.
- [sentence.subject.own](#subjects), [subjects.chain](semantics.md#requirements): where a `from` line's path starts.
- [parts.path](#parts): a part's own path starts inside the subject.

<!-- examples: sentence.path.start -->

**Examples**

| Check                 | Input                                                | Result                         |
|-----------------------|------------------------------------------------------|--------------------------------|
| `$input.flag is true` | `{"things": [{"id": "t1"}], "flag": true}`           | satisfied                      |
| `$input.flag is true` | `{"things": [{"id": "t1"}]}`                         | absent, $input.flag is missing |
| `$params.k is "a"`    | `{"things": [{"id": "t1"}]}`<br>params: `{"k": "a"}` | satisfied                      |

<!-- end examples -->

**[sentence.path.subject]** The subject's name, as the requirement's `subject` gives it, MUST read the subject itself, whatever the subject holds, `null` included, where an assertion starts: on the left of a check, after an `and` between assertions, at the start of an `any_of` option, and after `every`, `some`, `count of` and `sum of`, on the lines under a `for` line too. A check on the name MUST read the subject as a check on a field reads the value there. A row's `inputs`, an `$applies` row's included, MUST name the subject by its name, and an item of it as an item of a field's list is named, with the subject's name in place of the path, and a message SHOULD do the same. A name that [sentence.path.string](#paths) doesn't write bare, or that is a word of the grammar, is written there as a JSON string and MUST still read the subject. The name MUST win over a field of the same name, which is written with a dot in front, and a row's `inputs` MUST print the dot: with subject `region`, `region is an object` reads the subject, not a field `region`. On the left of a `whose` and after `sorted by`, the name is the item's field, as [sentence.resolve.clause](#where-a-name-resolves) says.

Follows from:

- [sentence.words](#words-a-field-cant-be-called): the words of the grammar, and the dot in front of a field.

Known gaps: [OPEN.md](OPEN.md#where-both-engines-differ-from-a-rule)

**[sentence.path.subject.name]** A subject MAY have any name. A subject called `it`, `It` or `items` MUST be read as any other subject, and `it` is an ordinary word: a field, an alias, a part and a `for` alias MAY all be called `it`. A subject called `item`, a word of the grammar, is written in double quotes, and its field as `.item`, as [sentence.path.subject](#paths) says.

**[sentence.path.subject.step]** The subject's name followed by a step, a position in brackets or `named by` MUST read the subject inside a relative clause, unless the path is a field of the focus there. Elsewhere the line MUST be written wrong with `<path>: nothing can follow <name>, which means the subject: for a field called <name>, write ".<field>"`, `<path>` as written and `<field>` the name as a key with the steps after it, escaped as in a JSON string. But `named by <name>`, and `named by <name>.<key>` outside a relative clause, MUST give `named by <name>: <name> is the whole subject, so it can't name a key`. On its own `from` line, the subject is the candidate ([sentence.subject.own](#subjects)). Inside a relative clause:

1. A bare key of `<name> named by <key>` is the focus's, as a bare name is. A focus without the key, or a key that names no field of the subject, MUST fail as `absent`, and the message SHOULD name the item.
2. A key written `<name>.<key>`, after any path, MUST read the subject's field, and the keys after it belong to the key ([sentence.path.dynamic.end](#paths)). A key that is missing, `null` or not text MUST fail as in a plain check.

Follows from:

- [sentence.resolve.clause](#where-a-name-resolves): where a relative clause makes the name a field of the focus.
- [sentence.path.index](#paths): what a position gives on a list.
- [sentence.path.dynamic](#paths): how a `named by` key is read.

Known gaps: [OPEN.md](OPEN.md#where-ergorego-and-the-rust-engine-differ)

**[sentence.path.subject.position]** A position in words before the subject's name, like `first of <name>`, MUST read an item of a subject that is a list wherever it reads one of a field's list.

Follows from:

- [sentence.path.index](#paths): what a position gives on a list.
- [sentence.path.subject](#paths): what the subject's own name reads.

**[sentence.path.subject.right]** The subject's name MUST read the subject on the right side of a phrase too, as a term of `plus`, after a `count of` or a `sum of` there, and on the right of a `whose`, where a name written with a dot is the item's own field. A name in double quotes on the right side is a value, as any quoted string is, and MUST NOT read the subject. As the key of a `named by`, the name is written wrong, as [sentence.path.subject.step](#paths) says.

Follows from:

- [sentence.path.argument](#paths): a quoted string on the right side is text.
- [sentence.resolve.clause](#where-a-name-resolves): what the right of a `whose` reads.

**[sentence.path.part]** A part's alias, declared with `has`, MUST be read as a bare first key wherever a bare first key reads the subject, and MUST give the rows of the path it stands for. Inside a relative clause, the alias MUST read the part on the right side, and on the left only in its subject's own `from` line. `named by` a bare word that is a part's alias MUST be written wrong, with `"named by <alias>" reads a part, which isn't supported yet`, and `named by` the alias followed by keys MUST read the part's field ([sentence.path.dynamic.first](#paths)). For now, when the part's own path has a `named by` key, like `pc: conf named by $params.s`, `named by` the alias followed by keys MUST be written wrong, with `"named by <key>" reads a part, which isn't supported yet`, like `"named by pc.k" reads a part, which isn't supported yet`. A part's own path is written as a `from` line's path is, so it never starts with an alias.

Follows from:

- [parts.syntax](#parts), [parts.path](#parts): how a part and its path are written.
- [parts.where](semantics.md#parts): where an alias reads its part.
- [parts.swap](semantics.md#parts): the rows of a path read through a part.
- [sentence.resolve.clause](#where-a-name-resolves): the two sides of a relative clause.

**[sentence.path.index]** A position MUST read one item of the list the rest of the path ends at, counting from 1: `item <n> of` the nth item, `item <n> from last of` the nth from the end, and `first of` and `last of` the ends. The path after `of` is the whole rest of the path, so a field of the picked item has no word form: name the item on a `for` line, or write the path with brackets. `item 0 of` MUST be written wrong. A row's `inputs` MUST print a position that ends the path in the word form, and one a key follows in brackets, and a message SHOULD do the same.

Follows from:

- [sentence.for.pick](#the-for-line): a position on a `for` line.
- [sentence.path.brackets](#paths): brackets count from 0.

Known gaps: [OPEN.md](OPEN.md#where-both-engines-differ-from-a-rule)

<!-- examples: sentence.path.index -->

**Examples**

| Check                 | Input                                                 | Result                                   |
|-----------------------|-------------------------------------------------------|------------------------------------------|
| `item 2 of xs is "b"` | `{"things": [{"id": "t1", "xs": ["obj", "b", "c"]}]}` | satisfied                                |
| `item 2 of xs is "b"` | `{"things": [{"id": "t1", "xs": "ab"}]}`              | unusable, xs is "ab", which isn't a list |
| `first of xs is "a"`  | `{"things": [{"id": "t1", "xs": []}]}`                | absent, item 1 of xs is missing          |

<!-- end examples -->

**[sentence.path.argument]** The left side of a sentence MUST be read as a path. The right side MUST be read as a value or a path by these rules:

1. A quoted string is text, never a field.
2. A word of the grammar is never a field name: it is read as part of the phrase or as a value.
3. A field with one of those names is written with a dot in front, and so is a key that has to be quoted.
4. The dot MAY go on any field, and means the same as the bare name unless the bare name reads something else, like an alias or the subject's name, where the dot reads the field. A row's `inputs` MUST print the dot only where it's needed, and the check's `expression` SHOULD do the same.

Follows from:

- [sentence.words](#words-a-field-cant-be-called): the words of the grammar.
- [sentence.for.alias](#the-for-line): a field named like an alias.
- [sentence.value.path](#values): an argument that isn't a value is a path.

<!-- examples: sentence.path.argument -->

**Examples**

| Check             | Input                                                    | Result                         |
|-------------------|----------------------------------------------------------|--------------------------------|
| `x is .empty`     | `{"things": [{"id": "t1", "x": 1, "empty": 2}]}`         | value, x is 1, and .empty is 2 |
| `x is "y"`        | `{"things": [{"id": "t1", "x": "y", "y": "z"}]}`         | satisfied                      |
| `x is ."$schema"` | `{"things": [{"id": "t1", "x": "v1", "$schema": "v1"}]}` | satisfied                      |

<!-- end examples -->

**[sentence.path.dynamic]** `<path> named by <key>` MUST read the key that the path `<key>` holds, and `<key>` is the path written after `named by`, a position in words included ([sentence.path.index](#paths)), and it ends where that path ends, before a word like `is`, `whose` or `and`. A `named by` there is [sentence.path.dynamic.nested](#paths). It is `$params` or `$input` and the keys after it, or a path whose first name is read as [sentence.path.dynamic.first](#paths) says. The key is read as any path is, so one that is missing, `null` or not text fails the check as [path.ref_step](semantics.md#reading-a-path) says.

Follows from:

- [path.ref_step](semantics.md#reading-a-path), [path.field_step](semantics.md#reading-a-path): how a key held by a reference or a field is read.
- [sentence.path.start](#paths): where a bare first key is read.

Known gaps: [OPEN.md](OPEN.md#where-ergorego-and-the-rust-engine-differ)

<!-- examples: sentence.path.dynamic -->

**Examples**

| Check                           | Input                                                                                | Result                                                   |
|---------------------------------|--------------------------------------------------------------------------------------|----------------------------------------------------------|
| `obj named by $params.k is 1`   | `{"things": [{"id": "t1", "obj": {"b": 2}}]}`<br>params: `{"k": "b"}`                | value, obj named by $params.k is 2, and $params.k is "b" |
| `obj named by $params.k.v is 1` | `{"things": [{"id": "t1", "obj": {"b": 1, "v": 2}}]}`<br>params: `{"k": {"v": "b"}}` | satisfied                                                |
| `obj named by $params.k is 1`   | `{"things": [{"id": "t1", "obj": {"b": 1}}]}`<br>params: `{"k": ["b"]}`              | unusable, $params.k is ["b"], which isn't text           |

<!-- end examples -->

**[sentence.path.dynamic.end]** A lookup MUST end its path, so no step follows it: the words after the key's first name belong to the key. `obj named by $params.k.v` reads the key that `$params.k.v` holds, never a field `v` of what `obj named by $params.k` finds, so it fails as `unusable` when `$params.k` is text, because a field can't be read from text, as [path.field_step](semantics.md#reading-a-path) says. To read a field of what a lookup finds, name the lookup as a part or on a `for` line, then read the field of that.

**[sentence.path.dynamic.first]** The first name of a key MUST mean what the first name of any path means in the same place: the subject, a parent, a `for` alias, a part's alias, or a field of the subject or of the focus. Each name after it MUST be a field of what the name before it holds. So on a subject's own `from` line, `named by <name>.<key>` reads the candidate's `<key>`. When a name could mean two things, [sentence.path.start](#paths) MUST decide, so a `for` alias or a part's alias shadows a field with the same name. A key that starts with a name no path can start with there, like the subject's name followed by a key outside a relative clause, and a key that is the subject's name or a part's alias alone, MUST be written wrong as [sentence.path.subject.step](#paths) and [sentence.path.part](#paths) say. A part's own path keeps the keys [parts.path](#parts) allows, and an `identified_by` those [sentence.id.forms](#subjects) allows.

Follows from:

- [sentence.path.start](#paths), [sentence.resolve.clause](#where-a-name-resolves): what a first name reads, by where it stands.
- [sentence.subject.own](#subjects): the subject's own name on its own `from` line reads the candidate.
- [subjects.chain.parent](semantics.md#requirements): a parent's name after `named by` reads the parent.
- [sentence.path.part](#paths), [parts.swap](semantics.md#parts): a part's alias reads the path it stands for.

**[sentence.path.field]** `field named by <key>` at the start of a path MUST read the field whose name the key holds, of what a bare first key reads there: the subject, or the item in a `whose` or after `sorted by`. After a name `field` is a key; at the start, the field `field` is `.field`. For now it reads with any key at the top of an assertion: as a path, a term of `plus`, a piece of `followed by` or a list after `count of`, `sum of`, `every`, `some` or a position, on either side (on the right not after `<field> of <list> whose`), and as a `for` item; on either side of the `whose` of a `count of` or `sum of` that ends its left side, of an `every` or `some` that starts one, of a `for` item and a `from` line, and on the right after the latter's `every` or `some`; after `sorted by` and `named by each of`; and as either path of a time elapsed at the top, not after `every` or `some`, or in those `whose` but a `from` line's. Elsewhere the line MUST be written wrong, with `"field named by" isn't supported yet here`: in a `plus` or list inside those `whose`, a time elapsed beside `plus`, after `that`, in any other `whose`, and before `of`. In examples, [when.reading](#examples) applies.

Follows from:

- [sentence.path.dynamic](#paths), [sentence.path.dynamic.first](#paths): how the key is read and where it ends.
- [sentence.words](#words-a-field-cant-be-called): `field` is a word of the grammar, so a bare `field` is written wrong.
- [sentence.subject.from](#subjects), [parts.path](#parts), [sentence.id.forms](#subjects), [sentence.path.keys](#paths): it also starts a `from` line's path, the list after its `named by each of`, a part's path and an `identified_by`, with a key from `$params` or `$input`.

**[sentence.path.dynamic.nested]** A key MUST NOT hold another `named by`. A path with a second `named by`, one with `named by each of` included, MUST be written wrong, with `<key>` as everything written after the first `named by`, up to where the path ends, the other `named by` included, and one problem for the path. A check or a `for` line MUST give `named by <key>: a key can't hold another "named by": name the first lookup on a for line, like "for: … named by … as x"`, and a `from` line or a part, which have no `for` line, `named by <key>: a key can't hold another "named by": name the first lookup as a subject, and start this line at its name` ([sentence.subject.chain](#subjects)), a part with `from: ` in front ([parts.written_wrong](#parts)).

**[sentence.path.brackets]** Brackets are the other spelling of a position and of `named by`. A written number in brackets MUST pick a position, counting from 0, and a written string MUST pick a key. A reference in brackets MUST read a key as `named by` does, so it has to hold a string, and a number it holds MUST NOT pick a position. A step after a reference in brackets, like `obj[$params.k].v`, MUST be written wrong with `<path>: nothing can follow [<reference>], which looks up a key: name the lookup as a part or on a for line`, `<path>` and `<reference>` as written, because a lookup ends its path ([sentence.path.dynamic.end](#paths)). A step after a written position or key, like `xs[1].k` and `r["k"].x`, MUST stay. A row's `inputs` MUST print a path with brackets in the word form, apart from a position a key follows, and a message SHOULD do the same. A position above 9007199254740991, the largest whole number a 64-bit float holds exactly, MUST be written wrong, in brackets or after `item`, with `<number> can't be a list position`.

Follows from:

- [sentence.path.index](#paths): the word form of a position.
- [sentence.path.dynamic](#paths): how `named by` reads a key.
- [sentence.path.dynamic.end](#paths): a lookup ends its path.

<!-- examples: sentence.path.brackets -->

**Examples**

| Check                 | Input                                                                 | Result                          |
|-----------------------|-----------------------------------------------------------------------|---------------------------------|
| `obj[$params.k] is 1` | `{"things": [{"id": "t1", "obj": {"b": 1}}]}`<br>params: `{"k": "b"}` | satisfied                       |
| `xs[1] is "b"`        | `{"things": [{"id": "t1", "xs": ["a"]}]}`                             | absent, item 2 of xs is missing |
| `xs[1].k is 1`        | `{"things": [{"id": "t1", "xs": [{"k": 2}, {"k": 1}]}]}`              | satisfied                       |

<!-- end examples -->

**[sentence.path.keys]** In `from`, `<path> named by each of <list>` MUST make each listed key a subject. The list MUST be read from `$params` or `$input`, or be `field named by` a key, which reads the input's field the key names, and a path that starts anywhere else is written wrong. A key after `named by` in the list MUST start at `$params` or `$input`, or in a child at an ancestor's name ([sentence.subject.chain.parent](#subjects)), and the key of `field named by` there at `$params` or `$input` only. Any other first name MUST make the line written wrong with `unknown alias <name>`. Brackets are never this form, because a reference in brackets reads one key. A `from` line gives its subjects no name, so a check that needs a name for an item puts the walk on a `for` line, and the subject's fields are bare.

Follows from:

- [subjects.keyed.list](semantics.md#requirements): where the list is read from, and what a path that starts elsewhere gives.
- [sentence.path.brackets](#paths): a reference in brackets reads one key.

## Where a name resolves

A sentence decides what each name reads, never the data. These rules use four words. The **root** is where a path starts. The **focus** is what a name resolves against inside a relative clause, like each approver. A **relative clause** starts at `whose` or `that` and ends where its condition ends, and each `and whose …` or `and that …` starts a new one about the same focus. To **resolve** a name is to work out what it reads.

The words that put something in focus:

| word                                       | example                            | in focus                                    |
| ------------------------------------------ | ---------------------------------- | ------------------------------------------- |
| `every`, `some`                            | `every approvers.username …`       | each username                               |
| `count of`, `sum of`                       | `count of approvers …`             | each approver                               |
| `distinct` after one of those              | `every distinct xs.b …`            | each different `b`                          |
| a `for` item (`every`, `some`, a position) | `for: every approvers as approver` | each approver, named `approver`             |
| a `from` line                              | `from: deployments whose …`        | each deployment (each candidate subject)    |
| one of these inside a relative clause      | `xs whose count of ys.k is 1`      | each `k` of each x's `ys`, inside the focus |

Relative clauses, where names resolve against the focus:

| word                                | example                                             | resolves                          |
| ----------------------------------- | --------------------------------------------------- | --------------------------------- |
| `whose`                             | `approvers whose state is "APPROVED"`               | `state`: each approver's          |
| its right side                      | `deployments whose finished_at is after started_at` | `started_at`: each deployment's   |
| `that`                              | `ws that starts with "b"`                           | each w itself                     |
| `and whose`, `and that`             | `… and whose username …`                            | a new relative clause, same focus |
| `named by <key>` inside one         | `xs whose t named by k is 1`                        | `k`: each x's                     |
| `sorted by` (not a relative clause) | `last of commits sorted by timestamp`               | `timestamp`: each commit's        |

Everywhere else, names resolve from their root:

| place                                                     | example                                          | resolves                                                                                   |
| --------------------------------------------------------- | ------------------------------------------------ | ------------------------------------------------------------------------------------------ |
| the start of an assertion                                 | `author is "ann"`                                | the subject's `author`                                                                     |
| the phrase after `every`, `count of` …                    | `every approvers.username does not equal author` | `author`: the subject's                                                                    |
| `and` followed by a path or `every` …                     | `… and author is "ann"`                          | a new assertion from the root                                                              |
| lines under a `for`                                       | `approver.username is in $params.staff`          | `approver`: the alias; bare names: the subject's                                           |
| `plus` terms, `followed by` pieces, `elapsed from … to …` | `x is "v" followed by tag`                       | wherever they stand: from the root outside a relative clause, against the focus inside one |

Names that choose their own root, anywhere but where [sentence.resolve.clause](#where-a-name-resolves) makes them a field of the focus:

| name                    | set up by                                                                     | example                                                                    | root                                                                           |
| ----------------------- | ----------------------------------------------------------------------------- | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------ |
| `$input`, `$params`     | nothing: always there                                                         | `author is in $params.staff`                                               | the input, the params                                                          |
| a `for` alias           | `for: every approvers as approver`                                            | `approver.username is in $params.staff`                                    | each approver of the subject                                                   |
| a part                  | subject `pr` with `has: {coverage: attestations.coverage}`                    | `coverage.pct is at least 80`                                              | the subject's `attestations.coverage`, so it reads `attestations.coverage.pct` |
| a parent subject's name | subject `pr` with `from: artifact.pull_requests`, so `artifact` is its parent | `base equals artifact.branch`                                              | the artifact this pull request was read from                                   |
| the subject's name      | the requirement's `subject: pr`                                               | `pr is an object`, and `approvers whose username does not equal pr.author` | the subject itself. `pr.author` only inside a relative clause                  |
| a leading dot           | a field named like a grammar word or the subject, like `empty` or `pr`        | `.empty is true`, `.pr is "x"`                                             | no new root: escapes the clash and resolves where the bare name would          |

**[sentence.resolve.root]** Every path MUST start at a root: the subject, unless its first name is `$input`, `$params`, a `for` alias, a part, a parent subject's name or the subject's own name, which choose their own root. Outside a relative clause, a name MUST resolve from its root: at the start of an assertion, in the path after `every`, `some`, `count of` and `sum of`, on the right side of their phrase, after an `and` that starts a new assertion, in an `any_of` option, and on the lines under a `for` line. So a bare name there is the subject's field: `every approvers.username does not equal author` compares each username with the subject's `author`, and `every rows.n is at least m named by k` reads the subject's `m` and `k`. Comparing two fields of one item takes a `for` line, with the item's alias in front of each field.

Follows from:

- [sentence.path.start](#paths): what each first name reads.

Known gaps: [OPEN.md](OPEN.md#sentences-the-spec-doesnt-say-enough-about-yet)

<!-- examples: sentence.resolve.root -->

**Examples**

| Check                                   | Input                                                                              | Result    |
|-----------------------------------------|------------------------------------------------------------------------------------|-----------|
| `every distinct items.b is at least lo` | `{"prs": [{"id": "p", "lo": 3, "items": [{"b": 5, "lo": 1}, {"b": 5, "lo": 9}]}]}` | satisfied |

<!-- end examples -->

**[sentence.resolve.focus]** `every`, `some`, `count of` and `sum of` MUST put in focus each value their path ends at, and so does an item of a `for` line and of a `from` line. The path is taken as written, so in `count of approvers.username whose …`, the focus is each username. A condition that reads a field of a focus that isn't an object, `null` included, MUST fail as `not_an_object`, and its message SHOULD name the value after its item. A focus that is missing MUST fail a condition that reads it as `absent`, and one the path couldn't reach MUST fail as the path does. A `count of` or a `sum of` then takes the worst cause of its items, as [tally.walk](semantics.md#counts-and-sums-in-sentences) says.

Follows from:

- [walk.lists](semantics.md#every-and-some): how a path is walked and how it fails.

<!-- examples: sentence.resolve.focus -->

**Examples**

| Check                                                        | Input                                                                              | Result                                                                                                                |
|--------------------------------------------------------------|------------------------------------------------------------------------------------|-----------------------------------------------------------------------------------------------------------------------|
| `count of approvers.username whose state is "APPROVED" is 1` | `{"prs": [{"id": "p", "approvers": [{"state": "APPROVED"}, {"username": null}]}]}` | not_an_object, item 1 of approvers: username is missing; item 2 of approvers: username is null, which isn't an object |

<!-- end examples -->

**[sentence.resolve.clause]** A relative clause MUST resolve both sides of its condition against the focus, and `that` is the focus itself. On the left of the condition, every path MUST be a field of the focus, even when its first name is an alias, a part, a parent's name or the subject's own name. The left is the path after `whose`, the path after a `some`, `every`, `count of` or `sum of` there, and both paths of `<unit> elapsed from … to …` there. Only a part in its subject's own `from` line keeps its root there, read on each candidate, and a left side that starts at `$input` or `$params` MUST be written wrong ([sentence.resolve.clause.root](#where-a-name-resolves)). The field after `sorted by` is the item's too, and one named like a `for` alias takes a dot. Elsewhere, on the right side and as the key after `named by`, a name that chooses its own root MUST read that root, so with subject `pr`, `pr.author` on the right of a `whose` is the subject's `author`, and on its own `from` line, `named by pr.k` reads the candidate's `k` ([sentence.path.dynamic.first](#paths)). The conditions of a `from` line are relative clauses about each candidate, and so is a `for` item's `whose`.

Follows from:

- [sentence.resolve.root](#where-a-name-resolves): the names that choose their own root.
- [parts.where](semantics.md#parts): a part read on each candidate of its subject's own `from` line.
- [sentence.for.pick](#the-for-line): the field after `sorted by`.

<!-- examples: sentence.resolve.clause -->

**Examples**

| Check                                                                  | Input                                                                                        | Result                                                                    |
|------------------------------------------------------------------------|----------------------------------------------------------------------------------------------|---------------------------------------------------------------------------|
| `every status that is not k of tests whose kind is "unit" is "passed"` | `{"builds": [{"id": "b", "tests": [{"kind": "unit", "status": "passed", "k": "skipped"}]}]}` | not_an_object, item 1 of tests: status is "passed", which isn't an object |

<!-- end examples -->

**[sentence.resolve.clause.root]** A left side of a relative clause that starts at `$input` or `$params`, a lookup like `$params.limits named by kind` included, MUST be written wrong, with `<left> can't follow "whose", which reads a field of each item: put it on the right of the phrase`. `<left>` is the path as written, with a quoted key in brackets written after a dot. When `field named by <left>` reads in its place, the problem MUST go on with `, or write "field named by <left>" to read the field it names`: that is the path right after `whose`, with at least one key, no lookup and no `last of` or `from last`. After `count of`, `sum of`, `every` or `some` and in an elapsed time, `field named by` isn't supported yet, so only the first fix is said. So `whose $params.q is at most lo` is written `whose lo is at least $params.q`, or `whose field named by $params.q is at most lo` to read the item's field that `q` names.

Follows from:

- [sentence.resolve.clause](#where-a-name-resolves): the left of a relative clause is a field of the focus.
- [sentence.path.field](#paths): where `field named by` reads.
- [written_wrong.row](#written-wrong): the row that lists the problem, with `for: ` in front on a `for` line.

**[sentence.resolve.nested]** Inside a relative clause, the clause's focus MUST take the place of the root: a nested `every`, `some`, `count of` or `sum of` reads its path and its right side against that focus, and its own `whose` against its own new focus. So in `xs whose count of ys.k is 1`, `ys` is each x's, and the focus of the `count of` is each `k`.

Follows from:

- [sentence.resolve.root](#where-a-name-resolves): outside a relative clause, a name resolves from its root.
- [sentence.resolve.clause](#where-a-name-resolves): the conditions of a `from` line are about each candidate.

**[sentence.resolve.dot]** A leading dot only escapes a first name that clashes with a word of the grammar, an alias, a part, a parent's name or the subject's own name, and the name MUST resolve exactly where the bare name would: with the subject `pr`, `.pr` on the right of a one-line `every` is the subject's field `pr`, and on the right of a `whose` each item's.

Follows from:

- [sentence.words](#words-a-field-cant-be-called): the words of the grammar.
- [sentence.path.start](#paths): a first key written with a dot is a field.

## Subjects

**[sentence.subject.from]** A subject's `from` line MUST be read as a `for` item without `as`: a path, then optionally `named by each of` a list, then optionally conditions joined by `and`, each starting with `whose` or `that`. The key of a `named by` in the line's own path MUST start at `$params` or `$input`, or in a child at an ancestor's name ([sentence.subject.chain.parent](#subjects)), and any other first name MUST make the line written wrong with `unknown alias <name>`. A path that starts with `field named by` reads the input's field the key names, as a bare first key does, and starts at no subject, so its key MUST start at `$params` or `$input`: `from: field named by kind` and `from: field named by art.k` give `unknown alias kind` and `unknown alias art`.

Follows from:

- [sentence.for.line](#the-for-line): the shape of a `for` item.
- [sentence.subject.every](#subjects), [sentence.subject.member](#subjects), [sentence.distinct](#every-some-and-whose): what can go in front of the path.
- [subjects.from.list](semantics.md#requirements): a line whose path has more than one name needs `every` to read a list.
- [sentence.subject.condition](#subjects): what a condition can be.
- [sentence.resolve.clause](#where-a-name-resolves): each condition is a relative clause about each candidate subject, as a `whose` of a `for` item is about its item.

**[sentence.subject.every]** A `from` line MAY start with `every`, in front of its path, and then MUST read its path as [subjects.every](semantics.md#requirements) says.

Follows from:

- [subjects.every](semantics.md#requirements): what it reads, and that each value it ends at is a subject, with no `in`.
- [subjects.every.count](semantics.md#requirements): those subjects are counted once.
- [subjects.from](semantics.md#requirements), [subjects.from.list](semantics.md#requirements): a line with one name reads the items of a list without `every`, and a line with more than one name needs `every` to read one.
- [subjects.every.broken.no_list](semantics.md#requirements): with `every`, a path where no list is read fails.
- [subjects.every.child](semantics.md#requirements): a line that starts at another subject's name reads one parent at a time, with the parent under `in`.
- [subjects.every.subject_name](semantics.md#requirements): `every` never applies to a subject's name itself, and the message that says so.
- [subjects.chain.dot](semantics.md#requirements): a path that starts with a dot reads the input field, never a parent.
- [sentence.walk.steps](#every-some-and-whose): the path takes ten steps at most, and the message for an eleventh.

**[sentence.subject.every.keys]** A `from` line with `every` and `named by each of` MUST be written wrong, with `"every" can't go with "named by each of": start the from line at a subject to read its names one subject at a time`, because the names would be read under every list item, with no `in` to tell them apart.

Follows from:

- [subjects.keyed.list_before](semantics.md#requirements): the way to read the keys in each item is a child subject, which reads them one parent at a time.

**[sentence.subject.member]** `every member of` MAY stand in front of a `from` line's path, and the line then MUST read each member of the object the path ends at, whatever its key. `member` isn't a word of the grammar, but `of` is, so `every member of` can't start a path, and a field called `member` MUST still be read when written bare, as in `every member.x` or `every member of member`.

Follows from:

- [subjects.every.member](semantics.md#requirements): the path is read as after `every`, and no list is read at its end.

**[sentence.subject.member.place]** On a `from` line, `member of` MUST go right after `every`, and each of these lines MUST be written wrong, with its problem:

| Line                                     | Problem                                                                                  |
| ---------------------------------------- | ---------------------------------------------------------------------------------------- |
| `member of` without `every`              | `on a from line, "member of" goes after "every", like "every member of record.evidence"` |
| `distinct` with `member of`              | `"distinct" can't go with "every member of"`                                             |
| `every member of` and `named by each of` | the problem of [sentence.subject.every.keys](#subjects)                                  |

**[sentence.subject.member.elsewhere]** `member of` MAY also go after `every`, `some`, `count of` and `sum of` everywhere they go: in a check, in a `whose`, on the right side, after `plus` and on a `for` line. `distinct` with it MUST be written wrong everywhere, with `"distinct" can't go with "every member of"`.

Follows from:

- [walk.member](semantics.md#every-and-some), [tally.member](semantics.md#counts-and-sums-in-sentences): what it reads there.
- [sentence.for.line](#the-for-line): a problem of a `for` line has `for: ` in front.

<!-- examples: sentence.subject.member.elsewhere -->

**Examples**

| Check                                | Input                                                                             | Result                                         |
|--------------------------------------|-----------------------------------------------------------------------------------|------------------------------------------------|
| `every member of statuses is "DONE"` | `{"things": [{"statuses": {"build": "DONE", "sign-off": "FAILED"}, "id": "t1"}]}` | value, member sign-off of statuses is "FAILED" |

<!-- end examples -->

**[sentence.subject.condition]** A condition of a `from` line comes after `whose` or after `that`, and MUST be one line with no `whose` of its own, and one of these:

- `whose`, a path and a phrase
- `that` and a phrase, about the item itself
- `whose`, a `count of` or a `sum of`, and a comparison
- `whose` and a one-line `some` or `every`, which asks about the items of a list

Follows from:

- [sentence.flat](#the-shape-of-a-sentence): a `whose` in a check or on a `for` line takes no `some` or `every` condition.
- [sentence.resolve.clause](#where-a-name-resolves): the condition is a relative clause, so both its sides resolve against the candidate, and a parent subject's name on the right side reads the parent.
- [sentence.resolve.nested](#where-a-name-resolves): a `some` or `every` condition reads the candidate's list, and a bare name in its phrase is the candidate's field.
- [sentence.every.if_any](#every-some-and-whose): `every` takes `, if any,` and `some` doesn't, with the message that says so.

**[sentence.subject.condition.whose]** A `some`, `every`, `count of` or `sum of` condition with a `whose` of its own MUST be written wrong, with `a condition after "whose" can't have a "whose" of its own`.

**[sentence.subject.applies]** A subject's filters MUST be the conditions of its `from` line and those of the subjects it narrows, and its `$applies` expression SHOULD print each condition without its `whose` or `that`.

Follows from:

- [scope.filters](semantics.md#scope): each subject gets one `$applies` row when the definition has filters.
- [subjects.sentence.narrow](semantics.md#requirements): a subject that narrows another keeps the filters of the one it narrows, so a line with no conditions of its own still gets the row.
- [subjects.sentence.whose](semantics.md#requirements): the `expression` has the conditions in the order written, each in the report's spelling, joined with ` and `.
- [applies.inputs](semantics.md#present): the row lists each path the conditions read, once, sorted by name.
- [scope.out](semantics.md#scope): a subject whose row passes is in scope, and one whose row fails with `value` is out of scope.
- [scope.unreadable](semantics.md#scope): a subject a condition can't decide fails the requirement as `absent`, `null` or `unusable`, and doesn't drop out of it.
- [scope.failures](semantics.md#scope): the row has the `failures` that a check row of the same conditions has.

**[sentence.subject.applies.that]** A `that` condition is about the candidate subject itself, so the `$applies` row MUST name the candidate by the subject's name in its entry in `inputs`, plain, never quoted and never with a dot, because the name there is a label. The message SHOULD name the candidate the same way and start with `<name> is`. The `$applies` expression SHOULD write the name as a check has to: in double quotes when the name has a space or is a word of the grammar, bare otherwise.

**[sentence.subject.applies.walk]** A `some`, `every`, `count of` or `sum of` condition MUST give the cause that the same sentence gives as a check row, and the same entries in `inputs`, a path it reads outside its list included, like `artifact.owner` in `some files.owner is artifact.owner`, sorted as [applies.inputs](semantics.md#present) says.

Follows from:

- [walk.inputs](semantics.md#every-and-some), [tally.inputs](semantics.md#counts-and-sums-in-sentences): the entries in `inputs` of that check row.
- [sentence.every.empty](#every-some-and-whose), [sentence.every.if_any](#every-some-and-whose): an `every` over an empty list gives `value`, so the subject is out of scope, unless it has `, if any,`.

**[sentence.subject.chain]** A `from` line whose path starts at another subject's name and goes on MUST make a child subject of that subject, as [subjects.chain](semantics.md#requirements) says, like `every artifact.pull_requests` with `artifact` a subject of the same policy, and `artifact` itself `from: attestations_statuses named by $params.pr_attestation_name`. [sentences-findings.md](sentences-findings.md) lists the chains of the corpus.

Follows from:

- [subjects.chain.in](semantics.md#requirements): the child's rows carry the parent's id under `in`.
- [subjects.chain.count](semantics.md#requirements): `min_subjects` counts per parent.
- [subjects.chain.dot](semantics.md#requirements): a first key written with a dot is the input field, never the parent.

**[sentence.subject.chain.parent]** In a condition of a child subject's own `from` line, the parent's name MUST read the parent as it does in a check of the child, like `from: artifact.pull_requests whose base is artifact.branch`, except on the left of the condition, where the name is a field of the candidate, a `some`, `every`, `count of` or `sum of` path there included. The key written after `named by` in that line reads the parent by its name too. A grandchild's `from` line MUST read every ancestor by its name the same way.

Follows from:

- [sentence.resolve.clause](#where-a-name-resolves): on the left of a condition, a path is a field of the focus, but the key after `named by` reads its own root.
- [subjects.chain.parent](semantics.md#requirements), [subjects.chain.levels.read](semantics.md#requirements): a sentence reads the parent, and any ancestor, by its name, except where it is a field of the focus.
- [subjects.chain.dot](semantics.md#requirements): `.artifact` is always the field.

**[sentence.subject.quoted]** A subject whose name has a space or is a word of the grammar MUST start a chain with its name in double quotes, as a key with a space is written, because a bare word of the grammar is written wrong, see [sentence.words](#words-a-field-cant-be-called). A row's `inputs` MUST name a path that starts at such a parent subject's name and goes on after it, like a chain, with the name quoted the same way, and the report SHOULD write the name so everywhere else, in a `from` line and in a sentence that starts with that name. YAML takes no plain value that starts with a quote and goes on after it, so such a line goes in single quotes, like `from: '"production deployment".pull_requests'`, and so does any sentence that starts with a quoted key. A subject MUST NOT be named `$input` or `$params`, because those start a path at the input and at the params, so a requirement that uses one, directly or through a chain, MUST be written wrong.

Follows from:

- [sentence.words](#words-a-field-cant-be-called): the words of the grammar.
- [names.dollar](semantics.md#requirements): a name that starts with `$` is written wrong, with the problem it gives.

Known gaps: [OPEN.md](OPEN.md#sentences-the-spec-doesnt-say-enough-about-yet), a subject's name in double quotes on the right side of a phrase. `n is "x y".k` in a child of `x y` doesn't parse in either engine.

**[sentence.subject.narrow]** A `from` line whose path is another subject's name and nothing more narrows that subject, and its rows MUST carry the id and the `in` of the subject it narrows, so a subject that narrows a child subject keeps the child's parent under `in`.

Follows from:

- [subjects.sentence.narrow](semantics.md#requirements): which subjects a narrowing line keeps.
- [subjects.narrow.id](semantics.md#requirements), [subjects.chain.narrow](semantics.md#requirements): the id and the `in` it keeps.
- [subjects.chain.levels.narrow](semantics.md#requirements): narrowing doesn't count as a level of a chain.

**[sentence.subject.depth]** A chain MAY be three subjects deep, and a fourth subject MUST be written wrong.

Follows from:

- [subjects.chain.levels](semantics.md#requirements), [subjects.chain.levels.limit](semantics.md#requirements): how a chain of three subjects is read, and the problem of a fourth.

**[sentence.subject.own]** A subject's own name at the start of its own `from` path MUST read the input field of that name. On the left of a condition of that line the name is the candidate's field. Anywhere else on that line, like the right side of a `whose`, it MUST read the candidate itself, as it does in a check, and with a leading dot the candidate's field of that name. As the key after `named by` or in brackets, anywhere in a condition of that line, the name followed by keys, or after a position like `first of <name>`, MUST read the candidate too, as [sentence.path.dynamic.first](#paths) says, and the name alone MUST make the line written wrong, with `named by <name>: <name> is the whole subject, so it can't name a key` under `subjects.<name>.from`. A child's own name on its own line does the same. Any other subject's name MUST start a chain, and `$input` followed by a field MUST read the input field even when a subject has that field's name.

Follows from:

- [sentence.resolve.clause](#where-a-name-resolves): on the left of a condition, every path is a field of the focus.
- [sentence.resolve.dot](#where-a-name-resolves): a leading dot escapes the subject's own name.
- [sentence.subject.chain](#subjects): another subject's name starts a child subject.

**[sentence.id.forms]** An `identified_by` that is `its`, one or more spaces and `location`, `position` or `value` MUST be read as that form. Anything else MUST be read as a path, so `its` and `its.value` are paths, and a form written in double quotes is the field with that name. An `identified_by` that is neither MUST be written wrong, with `identified_by is a path, like "id" or "build.number", or "its location", "its position" or "its value"`, and so MUST a path whose key, after `named by`, after `field named by` or in brackets, starts at anything but `$params` or `$input`, like `meta named by name` or `field named by kind.a.b`. `its position` on a `from` line that can't read a list or members as written, one with more than one name and no `every`, MUST be written wrong, with `"its position" needs a from line that reads a list: write "its location"` under `subjects.<name>.identified_by`. On a subject listed by `named by each of`, or on one that narrows another, a form MUST have only that subject's own problem.

Follows from:

- [ids.forms](semantics.md#ids), [ids.forms.position](semantics.md#ids): what each form gives, and that a line that reaches its subject through no list gives the position `[]`.
- [subjects.from.names](semantics.md#requirements), [subjects.from.list](semantics.md#requirements): which `from` lines can read a list or members as written.
- [subjects.keyed.id](semantics.md#requirements), [subjects.narrow.id](semantics.md#requirements): the subject's own problem.
- [sentence.ends](#the-grammar): the whitespace at either end of an `identified_by` is dropped first.
- [report.subjects.identified_by](semantics.md#statuses): the report prints a form with one space between its words.
- [parts.syntax](#parts): a part's `identified_by` is a path, so a form there is written wrong.

**[sentence.subject.short]** A subject definition MAY leave out `from`, and then MUST read the input field named like the subject, and the subject still needs `identified_by`. A map from each subject's name to its definition is the only way to write `subjects`.

Follows from:

- [subjects.no_from](semantics.md#requirements): what a definition without `from` reads.
- [ids.source](semantics.md#ids): which subjects need `identified_by`.
- [policy.shape](#policies): `subjects` maps each subject's name to its definition.

## Values

**[sentence.value.scalar]** A value MUST be read as JSON reads a scalar: a string in double quotes, a number, `true`, `false` or `null`. A string MAY also be in single quotes, which keep every backslash as written apart from `\'`, a quote, and `\\`, a backslash, so a regular expression doesn't need them doubled. A number MUST be `0` or have a magnitude between `2.2250738585072014e-308` and `1.7976931348623157e308`, as a number in a policy does, and MUST have at most 15 significant digits, counted on the value without leading or trailing zeros. Any other number MUST make the line written wrong, one out of that range with `number out of range: <number>` and one with too many digits with `number with more than 15 significant digits: <number>`. A longer number can only come from the input or the params.

Follows from:

- [value.number](semantics.md#values): a longer number is compared on every digit.

<!-- examples: sentence.value.scalar -->

**Examples**

| Check                  | Input                                              | Result                                   |
|------------------------|----------------------------------------------------|------------------------------------------|
| `x is 1`               | `{"things": [{"id": "t1", "x": "1"}]}`             | unusable, x is "1", which isn't a number |
| `x matches '^\s*FROM'` | `{"things": [{"id": "t1", "x": "  FROM alpine"}]}` | satisfied                                |
| `x is 'a"b'`           | `{"things": [{"id": "t1", "x": "a\"b"}]}`          | satisfied                                |

<!-- end examples -->

**[sentence.value.list]** A list of values MUST be read as the values separated by `, `, with no brackets. A comma inside quotes MUST NOT separate values.

<!-- examples: sentence.value.list -->

**Examples**

| Check                      | Input                                       | Result          |
|----------------------------|---------------------------------------------|-----------------|
| `x is one of "a", "b"`     | `{"things": [{"id": "t1", "x": "c"}]}`      | value, x is "c" |
| `x matches "^a", "^b"`     | `{"things": [{"id": "t1", "x": "bcd"}]}`    | satisfied       |
| `x matches "^fix(, \|: )"` | `{"things": [{"id": "t1", "x": "fix, y"}]}` | satisfied       |

<!-- end examples -->

**[sentence.value.path]** An argument that isn't a value MUST be read as a path, so a quoted string compares with text and a bare name with a field, which is what the model's `equals` and `compare` split is for. `is` before a field MUST be read as `equals`, and the check's `expression` SHOULD print it as `equals`. So `environment is prod` compares with a field called `prod`, and the message for such a field when it is missing SHOULD suggest quotes.

Known gaps: [OPEN.md](OPEN.md#where-both-engines-differ-from-a-rule)

<!-- examples: sentence.value.path -->

**Examples**

| Check        | Input                                            | Result                        |
|--------------|--------------------------------------------------|-------------------------------|
| `x equals y` | `{"things": [{"id": "t1", "x": "a", "y": "b"}]}` | value, x is "a", and y is "b" |
| `x is y`     | `{"things": [{"id": "t1", "x": 1, "y": 1}]}`     | satisfied                     |

<!-- end examples -->

## Words a field can't be called

**[sentence.words]** These words MUST be read as part of a phrase, a quantifier, a position or a value, never as the first key of a path written bare: `a`, `after`, `alphabetically`, `an`, `and`, `as`, `at`, `before`, `between`, `count`, `days`, `distinct`, `each`, `empty`, `equal`, `every`, `false`, `field`, `first`, `hours`, `ignoring`, `in`, `item`, `last`, `less`, `minutes`, `more`, `named`, `not`, `null`, `of`, `on`, `one`, `or`, `plus`, `seconds`, `some`, `sorted`, `sum`, `that`, `to`, `true`, `weeks`, `whose`, `within`. Without this, `x is empty` could also compare `x` with a field called `empty`, and `count of x is 1` could start from a field called `count`. A field with one of these names MUST be written with a dot first, like `.empty`, `.that` or `.distinct`, on either side of the sentence, so that it's one rule and a parser never has to know which side it's on to read a key. Keys after the first are never words of the grammar, so `review.count` needs no dot.

Follows from:

- [sentence.grammar](#the-grammar): a bare first key is never a word of the grammar, which ABNF can't say.
- [sentence.condition.word](#every-some-and-whose): `that` starts a condition about the item itself.
- [sentence.distinct](#every-some-and-whose): `distinct` drops copies of an item.

<!-- examples: sentence.words -->

**Examples**

| Check               | Input                                                | Result                    |
|---------------------|------------------------------------------------------|---------------------------|
| `x is .empty`       | `{"things": [{"id": "t1", "x": 1, "empty": 1}]}`     | satisfied                 |
| `x is .empty`       | `{"things": [{"id": "t1", "x": 1}]}`                 | absent, .empty is missing |
| `review.count is 2` | `{"things": [{"id": "t1", "review": {"count": 2}}]}` | satisfied                 |

<!-- end examples -->

## `every`, `some` and `whose`

**[sentence.every.walk]** `every <path> <phrase>` MUST be read as an `every` check whose basic check is the phrase, and the check walks every list along the path, the first and the last included, so the phrase is asked of each value the path ends at. Because the last list is walked too, the phrase is asked of each item of that list, not of the list. So `contains`, `does not contain`, `contains all of`, `contains none of`, `contains some of` and `does not contain all of` after `every` or `some` MUST be written wrong, with `"<phrase>" after "every" or "some" would check each item of the last list, not the list: put the walk on a for line`. `every <list> does not equal <name>` and `<list> does not contain <name>` differ on an empty list, which `every` fails and `does not contain` passes.

Follows from:

- [walk.lists](semantics.md#every-and-some), [walk.start](semantics.md#every-and-some): how the path is walked, the value it starts at included.
- [walk.every](semantics.md#every-and-some): when `every` passes.
- [sentence.resolve.root](#where-a-name-resolves): a bare name on the right of the phrase is the subject's field.

<!-- examples: sentence.every.walk -->

**Examples**

| Check                                     | Input                                                                                         | Result                                                 |
|-------------------------------------------|-----------------------------------------------------------------------------------------------|--------------------------------------------------------|
| `every branches matches "^release/"`      | `{"releases": [{"id": "r1", "branches": ["release/1", "main"]}]}`                             | value, item 2 of branches is "main"                    |
| `every pull_requests.labels is not empty` | `{"releases": [{"id": "r1", "pull_requests": [{"labels": ["bug"]}, {"labels": ["a", ""]}]}]}` | value, item 2 of pull_requests: item 2 of labels is "" |

<!-- end examples -->

**[sentence.every.empty]** `every` over an empty list MUST fail with cause `value`, also when the empty list is the inner one of nested lists, because no items isn't proof that every item passes.

Follows from:

- [walk.lists](semantics.md#every-and-some): an empty list along the path fails as `value` unless `if_any` is true.
- [sentence.every.if_any](#every-some-and-whose): the words that set `if_any`.

<!-- examples: sentence.every.empty -->

**Examples**

| Check                                     | Input                                                                                  | Result                                       |
|-------------------------------------------|----------------------------------------------------------------------------------------|----------------------------------------------|
| `every commits.signed is true`            | `{"releases": [{"id": "r1", "commits": []}]}`                                          | value, commits is []                         |
| `every pull_requests.labels is not empty` | `{"releases": [{"id": "r1", "pull_requests": [{"labels": ["bug"]}, {"labels": []}]}]}` | value, item 2 of pull_requests: labels is [] |

<!-- end examples -->

**[sentence.every.if_any]** `, if any,` MAY go after the path of `every` and its `whose`, right before the phrase, and on a `for` line right before `as`, and then empty lists MUST pass at every level the walk reads, while a list that's missing, `null` or not a list still fails. There it reads as every item, if there are any left, and a parser can't take it for a value, because a value is never `if any`. With `some` it MUST be written wrong, with `"if any" can't go with "some"`, since an empty list would then pass a check that asks for at least one.

Follows from:

- [walk.lists](semantics.md#every-and-some): with `if_any` true, an empty list is skipped, and a list that's missing, `null` or not a list fails as `absent`, `null` or `unusable`.
- [sentence.for.line](#the-for-line): a problem of a `for` line has `for: ` in front.

<!-- examples: sentence.every.if_any -->

**Examples**

| Check                                                 | Input                                                                                  | Result                                              |
|-------------------------------------------------------|----------------------------------------------------------------------------------------|-----------------------------------------------------|
| `every pull_requests.commits.signed, if any, is true` | `{"releases": [{"id": "r1", "pull_requests": [{"commits": []}]}]}`                     | satisfied                                           |
| `every pull_requests.commits.signed, if any, is true` | `{"releases": [{"id": "r1", "pull_requests": [{"commits": [{"signed": true}]}, {}]}]}` | absent, item 2 of pull_requests: commits is missing |

<!-- end examples -->

**[sentence.some.walk]** `some <path> <phrase>` MUST walk its path as `every` does and be read as a `some` check, so an empty list fails with `value`.

Follows from:

- [sentence.every.walk](#every-some-and-whose): how the path is walked.
- [walk.some](semantics.md#every-and-some): when `some` passes, and the cause when it fails.

<!-- examples: sentence.some.walk -->

**Examples**

| Check                                | Input                                                                    | Result                 |
|--------------------------------------|--------------------------------------------------------------------------|------------------------|
| `some approvers.state is "APPROVED"` | `{"releases": [{"id": "r1", "approvers": []}]}`                          | value, approvers is [] |
| `some approvers.state is "APPROVED"` | `{"releases": [{"id": "r1", "approvers": [{}, {"state": "APPROVED"}]}]}` | satisfied              |

<!-- end examples -->

**[sentence.distinct]** `distinct` MAY go right after `every`, `some`, `count of` or `sum of`, before the path, wherever they stand: in a check, in a `whose`, on the right side, after `plus`, on a `for` line and on a `from` line, like `count of distinct commits.author is at least 2`, `for: every distinct deployments as d` or `from: every distinct sbom.components`. `distinct` MUST drop the items that are exactly the same as an earlier one. A row names the check by its text, as for any walk, so `count of distinct commits.author` MUST list `count of distinct commits.author` and `commits[].author` in its `inputs`. There is no `distinct by` a field: items that share an id but differ in anything else are evidence that disagrees, and Ergo keeps them all.

Follows from:

- [walk.distinct](semantics.md#every-and-some): what `every distinct` and `some distinct` drop and check.
- [tally.distinct](semantics.md#counts-and-sums-in-sentences): what `count of distinct` and `sum of distinct` count or add.
- [for.distinct](semantics.md#for): what an item with `distinct` on a `for` line stands for.
- [subjects.distinct](semantics.md#requirements): the subjects a `from` line with `every distinct` makes.

<!-- examples: sentence.distinct -->

**Examples**

| Check                                            | Input                                                                              | Result    |
|--------------------------------------------------|------------------------------------------------------------------------------------|-----------|
| `count of distinct commits.author is at least 2` | `{"s": {"commits": [{"author": "ann"}, {"author": "ann"}, {"author": "bob"}]}}`    | satisfied |
| `every distinct items.b is at least lo`          | `{"prs": [{"id": "p", "lo": 3, "items": [{"b": 5, "lo": 1}, {"b": 5, "lo": 9}]}]}` | satisfied |

<!-- end examples -->

**[sentence.distinct.place]** `distinct` anywhere else MUST be written wrong:

- after a position or in the middle of a sentence, like `for: every xs as x, distinct first of ys as y` or `every xs whose distinct y is 1`, with `"distinct" goes after "every", "some", "count of" or "sum of"`;
- on a `from` line without `every`, like `from: distinct sbom.components`, with `on a from line, "distinct" goes after "every", like "every distinct sbom.components"`;
- at the start of a sentence, like `distinct commits.author is "ann"`, which doesn't parse, and at the start of a `for` line, whose problem says that an item starts with `every`, `some` or a position.

`distinct` has a scope: the value its path points at. A phrase after `every distinct` or `some distinct` can read anything, and a bare name or a name written with a dot resolves from the subject, so it MUST read the same for every copy. A bare field called `distinct`, like `distinct is 1`, `x is distinct`, `distinct.a is 1` or `from: every xs whose distinct is 1`, MUST be written wrong too, as [sentence.words](#words-a-field-cant-be-called) says.

Follows from:

- [sentence.resolve.root](#where-a-name-resolves): where a bare name resolves outside a relative clause.
- [sentence.resolve.dot](#where-a-name-resolves): a name with a dot resolves where the bare name would.

<!-- examples: sentence.distinct.place -->

**Examples**

| Check                                    | Input                                                    | Result    |
|------------------------------------------|----------------------------------------------------------|-----------|
| `every distinct t.fs.k is at least t.lo` | `{"s": {"ts": [{"fs": [{"k": 5}, {"k": 5}], "lo": 1}]}}` | satisfied |

<!-- end examples -->

**[sentence.walk.steps]** The path after `every`, `some`, `count of` or `sum of` MUST take ten steps at most, and an eleventh MUST be written wrong, with `"every" over more than ten steps isn't supported yet` for a `from` line's `every` and `"every" and "some" over more than ten steps aren't supported yet` everywhere else. The limit holds wherever the path is: in a check, on a `for` line, in a `whose`, in an `any_of` option, on either side of a phrase, after `plus`, and in a `from` line's `every` and `whose`. Steps are counted like this:

1. Each name is a step, whether or not it walks a list, and so is a `for` alias the path starts at and a position, like `first of`.
2. `$input` and `$params` aren't steps, in a `from` line too.
3. A part the path reads counts its own path, its position included, in place of its alias, and a parent's part in place of the parent's name and the alias.
4. On the left side of a `whose`, a name is the item's field, with a dot or not, so no part counts there. On the right side a part counts, a parent's part included.

A part that isn't walked has no limit. A `for` line's pick isn't a walk: its path takes ten names at most, and its position isn't counted.

Follows from:

- [sentence.path.part](#paths): a path that starts at a part reads the part's own path.
- [sentence.resolve.clause](#where-a-name-resolves): on the left of a condition, every path is a field of the focus.

**[sentence.condition.word]** Every condition of a `whose` chain MUST start with its own word, and the word MUST be there after each `and`. After `whose` comes the path of a field and a phrase, like `whose state is "APPROVED"`. After `that` comes only a phrase, and it is about the item itself, whatever the item holds, like `every ws that starts with "b"` for a list of strings. The two mix: `every ws that starts with "b" and that ends with "y"`, and `deployments whose environment is "prod" and whose change_type is "emergency"`. An `and` followed by `whose` or `that` MUST add a condition, and an `and` followed by a path MUST start a new assertion. An `and` followed by a bare phrase, like `whose a is 1 and b is 2`, MUST be written wrong, and so MUST a `whose` or `that` that has no phrase after it. A `that` goes everywhere a `whose` goes: a `from` line, a check with `every`, `some`, `count of` or `sum of`, and a `for` line.

Follows from:

- [sentence.flat](#the-shape-of-a-sentence): `and` joins conditions and whole assertions, and nothing else.
- [sentence.resolve.clause](#where-a-name-resolves): a condition is a relative clause, and `that` is the focus itself.

**[sentence.that.name]** In a check, a list walked with a `that` MUST be named in the row's `inputs` as one walked with a `whose` is: `count of ws that starts with "b" is 2` lists `count of ws that starts with "b"` and `ws[]`.

Follows from:

- [walk.inputs](semantics.md#every-and-some), [tally.inputs](semantics.md#counts-and-sums-in-sentences): how the row's `inputs` name a walked list.

**[sentence.whose.item]** `whose` MUST keep the items that pass every one of its conditions, and the phrase after the conditions MUST be asked of the focus, the value the conditions are about, and not of a field of it. To filter on one field and check another, the item goes on a `for` line, and an assertion under it checks the other field through the item's alias.

Follows from:

- [sentence.resolve.focus](#where-a-name-resolves): the focus is the value the quantified path ends at.
- [walk.items](semantics.md#every-and-some): how the conditions decide each item, and what the phrase reads.
- [sentence.for.scope](#the-for-line), [for.try](semantics.md#for): an assertion under a `for` line reads an item through its alias.

**[sentence.whose.undecided]** An item that a condition can't decide, because a field it reads is missing, `null` or the wrong type, MUST NOT be left out: the item is undecided. `exists` and `does not exist` are the exception, because a missing field is their answer, and an `exists` that finds its field missing or `null` MUST leave the item out, even when another condition can't decide it. So an undecided item fails `every`, `count of` and `sum of` with its cause, and under `some` it counts as an item that failed, so another item can still pass the check.

Follows from:

- [walk.items](semantics.md#every-and-some): the order in which the conditions decide an item.
- [walk.every](semantics.md#every-and-some), [walk.some](semantics.md#every-and-some), [tally.whose](semantics.md#counts-and-sums-in-sentences): the cause a check takes from undecided items.

<!-- examples: sentence.whose.undecided -->

**Examples**

| Check                                                             | Input                                                                                | Result                                                                                |
|-------------------------------------------------------------------|--------------------------------------------------------------------------------------|---------------------------------------------------------------------------------------|
| `every pull_requests whose count of reviews is at least 2 exists` | `{"releases": [{"pull_requests": [{"title": "x", "reviews": "none"}], "id": "r1"}]}` | unusable, item 1 of pull_requests: reviews is "none", which isn't a list or an object |
| `count of prs whose count of reviews is at least 2 is 1`          | `{"releases": [{"id": "r1", "prs": [{"reviews": [1, 2]}, {}]}]}`                     | absent, item 2 of prs: reviews is missing                                             |

<!-- end examples -->

**[sentence.whose.every]** Under `every`, an item that `whose` leaves out MUST NOT be checked, and when `whose` leaves no items, the check MUST fail with `value`, unless it has `if any`.

Follows from:

- [walk.every](semantics.md#every-and-some): `every` passes only when an item is left in, or `if_any` is true.

<!-- examples: sentence.whose.every -->

**Examples**

| Check                                                             | Input                                                                                       | Result                                                             |
|-------------------------------------------------------------------|---------------------------------------------------------------------------------------------|--------------------------------------------------------------------|
| `every pull_requests whose count of reviews is at least 2 exists` | `{"releases": [{"pull_requests": [{"title": "x", "reviews": [{"by": "a"}]}], "id": "r1"}]}` | value, pull_requests is [{"reviews": [{"by": "a"}], "title": "x"}] |

<!-- end examples -->

**[sentence.argument.subject]** After `count of` and `sum of`, the assertion is about one number for the subject, so a path in the argument MUST resolve as any name on the right side of the phrase does, and outside a relative clause a bare name there is the subject's field, like `total_usd` in `sum of stages.usd equals total_usd`.

Follows from:

- [sentence.resolve.root](#where-a-name-resolves), [sentence.resolve.nested](#where-a-name-resolves): a name on the right side of the phrase resolves from its root outside a relative clause, and against the focus inside one.

## A field in front of a list

**[sentence.of.form]** `<field> of <list> whose <conditions>` MUST read the field on each item of the list that the `whose` keeps. It goes right after `every` or `some` at the start of an assertion, or after a `count of` or a `sum of` that is alone on the left of an assertion, with `distinct` before the field when it's written. The field is a path that starts with a field name, bare, with a dot or in double quotes, and the list is a path with no position. A `whose` or a `that` belongs to the name right before it: the `whose` and every `and whose` after the list keep the list's items, and a `that` written between the field and `of` keeps the field's values. Anywhere else, like on the right side of a phrase, in a condition, after `plus`, on a `for` line or a `from` line, the form MUST NOT read, and nor does a sentence with the field or the list missing, a second `of`, or a `whose` between the field and `of`. After a pick it is written wrong, as [sentence.of.pick](#a-field-in-front-of-a-list) says.

Follows from:

- [sentence.of.kept](#a-field-in-front-of-a-list): what the `whose` and the `that` keep.

<!-- examples: sentence.of.form -->

**Examples**

| Check                                                         | Input                                                                                     | Result                                                             |
|---------------------------------------------------------------|-------------------------------------------------------------------------------------------|--------------------------------------------------------------------|
| `every commits.sha of prs whose state is "merged" is "ok"`    | `{"builds": [{"id": "b1", "prs": [{"commits": {"sha": "bad"}, "state": "merged"}]}]}`     | value, item 1 of prs: commits.sha is "bad"                         |
| `count of distinct status of tests whose kind is "unit" is 2` | `{"builds": [{"id": "b1", "tests": [{"kind": "e2e", "status": "a"}]}]}`                   | value, count of distinct status of tests whose kind is "unit" is 0 |
| `sum of duration of tests whose kind is "unit" is at most 15` | `{"builds": [{"id": "b1", "tests": [{"kind": "e2e"}, {"duration": 4, "kind": "unit"}]}]}` | satisfied                                                          |

<!-- end examples -->

**[sentence.of.dot]** `<field> of <list>` with no `whose` after the list MUST be read as the dot path `<list>.<field>`, and a row's `inputs` MUST name it as the dot path. The check's `expression` and its messages SHOULD print the dot path too. A `that` between the field and `of` then belongs to the walk, as it would after the dot path.

<!-- examples: sentence.of.dot -->

**Examples**

| Check                           | Input                                                                                                | Result                                     |
|---------------------------------|------------------------------------------------------------------------------------------------------|--------------------------------------------|
| `every "member" of tests is 1`  | `{"builds": [{"id": "b1", "tests": [{"kind": "unit", "member": 1}, {"kind": "e2e", "member": 2}]}]}` | value, item 2 of tests: member is 2        |
| `count of status of tests is 2` | `{"builds": [{"id": "b1", "tests": [{"kind": "unit", "status": "a"}, {"kind": "unit"}]}]}`           | absent, item 2 of tests: status is missing |

<!-- end examples -->

**[sentence.of.that]** A `that` between the field and `of` MUST NOT have `of` on its right side, as in a position, a `count of` or a `sum of`, so that no sentence has two `of` to tell apart. Such a line MUST be written wrong with `a "that" in front of the list can't have "of" on its right side: put the list on a for line`, with a `whose` after the list or without one. A phrase with `of` in its own words, like `is one of`, is fine.

<!-- examples: sentence.of.that -->

**Examples**

| Check                                                                          | Input                                                                                         | Result    |
|--------------------------------------------------------------------------------|-----------------------------------------------------------------------------------------------|-----------|
| `every status that is not "skipped" of tests whose kind is "unit" is "passed"` | `{"builds": [{"id": "b", "tests": [{"kind": "unit", "status": "passed"}, {"kind": "e2e"}]}]}` | satisfied |

<!-- end examples -->

**[sentence.of.pick]** A pick, which is `first of`, `last of`, `item <n> of` or `item <n> from last of`, in front of `<field> of <list> whose <conditions>`, with a `that` between the field and `of` or without one, MUST make the line written wrong with `a pick goes on a for line, like "for: first of items whose ok is true as x"`, whatever the pick word and the field. A pick with no `whose` after the list, a pick of a list with a `whose` and no field, and `item 0 of` MUST NOT get this problem.

Follows from:

- [sentence.for.pick](#the-for-line): the pick on a `for` line.

**[sentence.of.words]** A field named like a word that takes `of`, which are `count`, `sum`, `first`, `last` and `member`, is written with a dot in front: `every .count of tests whose kind is "unit" is at least 1` MUST read each test's `count`. Without the dot, the word of the grammar MUST win, so `count of tests whose kind is "unit" is at least 1` counts the unit tests, and `every member of xs` walks the members of `xs`. The field is a path, so [sentence.words](#words-a-field-cant-be-called) holds for its first key too, with a `whose` after the list or without one.

**[sentence.of.steps]** The list and the field of a `<field> of <list> whose <conditions>` MUST take ten steps together at most, as [sentence.walk.steps](#every-some-and-whose) counts them, and an eleventh MUST make the line written wrong, after `every`, `some`, `count of`, `sum of` and `distinct`.

**[sentence.of.kept]** With a `whose` after the list, after `every` or `some`, the `whose` and every `and whose` MUST keep the list's items as they do in `every <list> whose <conditions>`, a `that` between the field and `of` MUST keep them by the field's value, and the assertion MUST be read on the field of each item they keep.

Follows from:

- [walk.kept](semantics.md#every-and-some): how it is checked.
- [sentence.whose.item](#every-some-and-whose): what a `whose` keeps.

<!-- examples: sentence.of.kept -->

**Examples**

| Check                                                      | Input                                                                                      | Result                                                   |
|------------------------------------------------------------|--------------------------------------------------------------------------------------------|----------------------------------------------------------|
| `every status of tests whose kind is "unit" is "passed"`   | `{"builds": [{"id": "b", "tests": [{"kind": "e2e"}, {"kind": "unit", "status": "no"}]}]}`  | value, item 2 of tests: status is "no"                   |
| `every commits.sha of prs whose state is "merged" is "ok"` | `{"builds": [{"id": "b1", "prs": [{"commits": [{"sha": "ok"}, {}], "state": "merged"}]}]}` | absent, item 1 of prs: item 2 of commits: sha is missing |

<!-- end examples -->

## Derived values

**[sentence.derived.count]** `count of <path>` MUST walk the path as `every` does and count the values it ends at, and with `whose` only the items that pass.

Follows from:

- [tally.walk](semantics.md#counts-and-sums-in-sentences), [tally.count](semantics.md#counts-and-sums-in-sentences), [tally.whose](semantics.md#counts-and-sums-in-sentences): how the path is walked, what is counted and which items a `whose` keeps.

<!-- examples: sentence.derived.count -->

**Examples**

| Check                                             | Input                                                                                   | Result                                     |
|---------------------------------------------------|-----------------------------------------------------------------------------------------|--------------------------------------------|
| `count of findings is 2`                          | `{"releases": [{"findings": [{"id": 1}, {"id": 2}, {"id": 3}], "id": "r1"}]}`           | value, count of findings is 3              |
| `count of findings whose severity is "high" is 1` | `{"releases": [{"findings": [{"severity": "high"}, {"severity": "low"}], "id": "r1"}]}` | satisfied                                  |
| `count of pull_requests.commits is 3`             | `{"releases": [{"pull_requests": [], "id": "r1"}]}`                                     | value, count of pull_requests.commits is 0 |

<!-- end examples -->

**[sentence.derived.sum]** `sum of <path>` MUST add up the values the path ends at, and with `whose` or `that` only the values that pass. Its focus is the number it adds, which has no fields, so each of these MUST make the line written wrong, with the problem after it, where `<k>` is the first such name:

- a `whose` that reads a name against the focus, on either side, a `named by` key included: `whose <k>: "sum of" adds up numbers, which have no fields: to keep numbers by their value, write "that" instead of "whose"`
- a `that` with a name on its right read against the focus, a `named by` key included: `that <k>: "sum of" adds up numbers, which have no fields, so <k> can't be read from one: to read the subject's <k>, write "<subject>.<k>"`, where `<subject>` is the subject's name, and the problem stops before `: to read` when that name would need double quotes or the requirement has no subject

A name read from a root, like `$params`, an alias, a part, a parent or the subject's name, and a written value MUST NOT make the line written wrong. A `count of` whose `whose` or `that` reads a name against the focus MUST NOT be written wrong this way, because its focus can be an object.

Follows from:

- [tally.walk](semantics.md#counts-and-sums-in-sentences), [tally.sum](semantics.md#counts-and-sums-in-sentences), [tally.whose](semantics.md#counts-and-sums-in-sentences): how the path is walked, what is added, that a sum over no items is 0 and that numbers are added as decimals.
- [sentence.resolve.clause](#where-a-name-resolves): which names a `whose` or a `that` reads against the focus.

<!-- examples: sentence.derived.sum -->

**Examples**

| Check                                                         | Input                                                                                     | Result                        |
|---------------------------------------------------------------|-------------------------------------------------------------------------------------------|-------------------------------|
| `sum of items.usd is 30`                                      | `{"releases": [{"items": [{"usd": 10}, {"usd": 25}], "id": "r1"}]}`                       | value, sum of items.usd is 35 |
| `sum of items.usd is 0`                                       | `{"releases": [{"items": [], "id": "r1"}]}`                                               | satisfied                     |
| `sum of duration of tests whose kind is "unit" is at most 15` | `{"builds": [{"id": "b1", "tests": [{"kind": "e2e"}, {"duration": 4, "kind": "unit"}]}]}` | satisfied                     |

<!-- end examples -->

**[sentence.derived.plus]** `<term> plus <term>` MUST add numbers, and a term MUST be a path, a number, a `count of`, a `sum of` or an elapsed time. A `whose` or a `that` MUST end the terms before it, so `count of x whose n is m plus k is t` MUST read one way: `m plus k` is the condition's right side, and nothing is added to the count. A term added to a `count of` or a `sum of` with a `whose` goes before it, like `k plus count of x whose n is m is t`. On the right side of a phrase, a `count of` or a `sum of` with a `whose` MUST make the line written wrong, with `doesn't parse`.

Follows from:

- [tally.sum](semantics.md#counts-and-sums-in-sentences): the terms are added as decimals.
- [tally.fail](semantics.md#counts-and-sums-in-sentences): the sum fails as its worst term does.
- [sentence.derived.elapsed](#derived-values): an elapsed time is a term.
- [tally.whose](semantics.md#counts-and-sums-in-sentences): a `count of` or a `sum of` in a `whose` that starts at a root is read.

<!-- examples: sentence.derived.plus -->

**Examples**

| Check                              | Input                                                               | Result                                  |
|------------------------------------|---------------------------------------------------------------------|-----------------------------------------|
| `base plus 2 is 5`                 | `{"releases": [{"base": 4, "id": "r1"}]}`                           | value, base plus 2 is 6                 |
| `fee plus sum of items.usd is 0.3` | `{"releases": [{"fee": 0.2, "items": [{"usd": 0.1}], "id": "r1"}]}` | satisfied                               |
| `total is base plus 2`             | `{"releases": [{"total": 6, "base": 3, "id": "r1"}]}`               | value, total is 6, and base plus 2 is 5 |

<!-- end examples -->

**[sentence.derived.elapsed]** `<unit> elapsed from <path> to <path>` MUST read into an `elapsed` side, with the unit `seconds`, `minutes`, `hours`, `days` or `weeks`. `months` and `years` have no fixed length, so a line with one of them in the unit's place MUST be written wrong. Each path MUST be read as any other path of the sentence is. The elapsed time MAY go wherever a `count of` can: at the start of an assertion, as a term of `plus`, as the right side of a phrase, in the `whose` of a `count of`, a `sum of` or an `every`, and before `is between`. In a `whose`, an item whose end is before its start MUST be left out, as an item whose condition fails with `value` is. After `every` or `some`, and in a `from` line, the spec doesn't say yet what it does, see [OPEN.md](OPEN.md#sentences-the-spec-doesnt-say-enough-about-yet).

Follows from:

- [tally.elapsed](semantics.md#counts-and-sums-in-sentences): the number in each unit, its rounding, which values are times, and that an end before the start fails as `value`.
- [tally.fail](semantics.md#counts-and-sums-in-sentences): a path that can't be read fails the side with its cause, and the worst of the two wins.
- [sentence.words](#words-a-field-cant-be-called): `to` is a word of the grammar, so a field called `to` is written `.to`.
- [sentence.whose.item](#every-some-and-whose): a `whose` keeps only the items that pass.
- [sentence.derived.compare](#derived-values): the phrases that can follow.

<!-- examples: sentence.derived.elapsed -->

**Examples**

| Check                                                            | Input                                                                                                | Result                                                                |
|------------------------------------------------------------------|------------------------------------------------------------------------------------------------------|-----------------------------------------------------------------------|
| `days elapsed from started to ended is 1.5`                      | `{"vulns": [{"id": "v1", "started": 100, "ended": 129700}]}`                                         | satisfied                                                             |
| `days elapsed from .to to .days is 1`                            | `{"vulns": [{"id": "v1", "to": 0, "days": 86400}]}`                                                  | satisfied                                                             |
| `count of xs whose days elapsed from started to ended is 1 is 2` | `{"vulns": [{"id": "v1", "xs": [{"started": 0, "ended": 86400}, {"started": 0, "ended": 172800}]}]}` | value, count of xs whose days elapsed from started to ended is 1 is 1 |

<!-- end examples -->

**[sentence.derived.compare]** A `count of`, a `sum of`, a `plus` or an elapsed time MAY be followed by `is`, `equals`, `is not`, `does not equal`, `is ... within`, `equals ... within`, `is not ... within`, `does not equal ... within`, `is at least`, `is at most`, `is more than`, `is less than`, `is between` and `is not between`. Any other phrase after one of them MUST make the line written wrong, with `"<phrase>" can't follow a "count of", a "sum of" or a "plus"`.

Follows from:

- [sentence.phrase.aliases](#phrases): `is equal to` reads as `is` or `equals`.

<!-- examples: sentence.derived.compare -->

**Examples**

| Check                                       | Input                                                                                 | Result                        |
|---------------------------------------------|---------------------------------------------------------------------------------------|-------------------------------|
| `sum of items.usd equals total within 0.01` | `{"releases": [{"items": [{"usd": 0.1}, {"usd": 0.2}], "total": 0.305, "id": "r1"}]}` | satisfied                     |
| `count of findings does not equal limit`    | `{"releases": [{"findings": [{"id": 0}, {"id": 1}], "limit": 3, "id": "r1"}]}`        | satisfied                     |
| `count of findings is less than 2`          | `{"releases": [{"findings": [{"id": 0}, {"id": 1}], "id": "r1"}]}`                    | value, count of findings is 2 |

<!-- end examples -->

**[sentence.derived.fail]** `count of` and `sum of` MUST fail on a list that's missing, `null` or not a list as `every` and `some` fail on the list they walk, and `sum of` MUST fail on a value to add that isn't a number as [tally.sum](semantics.md#counts-and-sums-in-sentences) says.

Follows from:

- [walk.lists](semantics.md#every-and-some), [tally.walk](semantics.md#counts-and-sums-in-sentences): a list that's missing, `null` or not a list fails as `absent`, `null` or `unusable`.
- [tally.sum](semantics.md#counts-and-sums-in-sentences): a value to add that's missing fails as `absent`, `null` as `null`, and anything else that isn't a number as `unusable`.

<!-- examples: sentence.derived.fail -->

**Examples**

| Check                    | Input                                                                 | Result                                                       |
|--------------------------|-----------------------------------------------------------------------|--------------------------------------------------------------|
| `count of findings is 2` | `{"releases": [{"id": "r1"}]}`                                        | absent, findings is missing                                  |
| `sum of items.usd is 30` | `{"releases": [{"items": [{"usd": 10}, {"usd": "20"}], "id": "r1"}]}` | unusable, item 2 of items: usd is "20", which isn't a number |
| `sum of items.usd is 30` | `{"releases": [{"items": null, "id": "r1"}]}`                         | null, items is null                                          |

<!-- end examples -->

## The `for` line

**[sentence.for.line]** A check written with `assert` MAY have a `for` line, which holds one or two items separated by `, `. Each item MUST be `every` or `some`, a path, an optional `whose` with its conditions, and `as` and an alias, or pick one item as [sentence.for.pick](#the-for-line) says, or name one value as [sentence.for.lookup](#the-for-line) says. The items MUST nest left to right, so a later item MAY read an earlier item's alias. A third item MUST make the check written wrong, with `for: a for line holds two items at most`. A problem with the `for` line, its `whose` included, MUST be listed under the check with `for: ` in front, like `for: doesn't parse` or `for: values of mixed types`, apart from an alias named like a subject or a part, as [sentence.for.alias](#the-for-line) says.

Follows from:

- [sentence.check](#the-shape-of-a-sentence): the fields of a check written as an object.
- [for.walk](semantics.md#for), [for.try](semantics.md#for), [for.pass](semantics.md#for): how each item is walked, how a later item is walked again for each item of the first, and how the check passes.

**[sentence.for.scope]** In `assert` and in a later item of a `for` line, a bare first key MUST resolve from its root as [sentence.resolve.root](#where-a-name-resolves) says, so one that isn't an alias, a part, a parent's name or the subject's own name reads the subject's field, and an item MUST be read through its alias. Inside an item's own `whose`, a bare first key MUST read that item's field.

Follows from:

- [sentence.resolve.root](#where-a-name-resolves): on the lines under a `for` line, a name resolves from its root, so a bare name is the subject's field.
- [sentence.resolve.clause](#where-a-name-resolves): an item's `whose` is a relative clause about the item, whose left side reads the item's field even when an alias has its name.
- [sentence.resolve.dot](#where-a-name-resolves): a field named like an alias is written with a dot, the item's in a `whose` and the subject's after a one-line `every` or `some`.
- [sentence.path.start](#paths): an alias shadows a field with the same name.

**[sentence.for.alias]** For the rest of the check, an alias MUST read what it stands for in place of a field with the same name, the subject's or an item's, everywhere but on the left side of a `whose`. `params`, `input` and a word of the grammar MUST NOT be an alias, and MUST make the check written wrong, with `for: <word> can't be an alias`. Each of these MUST make the check written wrong too, with the problem after it:

- the same alias on two items of the line: `for: <alias> is given twice`
- an alias named like a subject of the policy, the check's own, a parent or any other: `<alias> can't be an alias: it's a subject's name`
- an alias named like a part of the check's own subject, of a parent or grandparent subject, or of a subject they narrow: `<alias> can't be an alias: it's a part of <subject>`, where `<subject>` is the subject that declares the part
- a bare key after `named by` on the line that is an alias the line gives only at that item or a later one: `for: unknown alias <alias>`

Follows from:

- [sentence.path.start](#paths), [sentence.resolve.clause](#where-a-name-resolves): an alias shadows a field with the same name, apart from the left side of a `whose`.
- [sentence.resolve.dot](#where-a-name-resolves): a dot in front, like `.env`, reads the field.
- [sentence.path.dynamic](#paths): any other bare key after `named by` is a field.
- [for.named_by](semantics.md#for): an alias is given before it's used.

Known gaps: [OPEN.md](OPEN.md#where-both-engines-differ-from-a-rule)

**[sentence.for.fail]** Each item of a `for` line MUST fail as a one-line `every` or `some` over its path does: `some` over an empty list fails, and so does `every` unless the item says `if any`, a path that's missing, `null` or not a list fails as `absent`, `null` or `unusable`, and an item a `whose` can't decide fails the try with its cause.

Follows from:

- [for.walk](semantics.md#for), [for.pass](semantics.md#for): how an item is walked and how its failures fail the check.
- [walk.lists](semantics.md#every-and-some), [sentence.every.empty](#every-some-and-whose), [sentence.every.if_any](#every-some-and-whose), [sentence.whose.undecided](#every-some-and-whose): how a one-line `every` or `some` fails.

Known gaps: [OPEN.md](OPEN.md#where-ergorego-and-the-rust-engine-differ)

**[sentence.for.pick]** An item MAY start with a position in place of `every` or `some`, and then its alias MUST stand for one item. After the path and an optional `whose`, `sorted by` and a field of the item, optionally followed by `alphabetically`, MAY order the items before the position counts. That field MUST be the item's, even when it is named like the subject, a parent subject or a part, and brackets after it MUST pick a position in the field. Each of these MUST make the check written wrong, with the problem after it, and the last three SHOULD give that text:

- an index in brackets in place of a position, like `t[0] as i`: `for: an item starts with "every", "some" or a position, like "last of"`
- `sorted by` after `every` or `some`: `for: "sorted by" goes after a position, like "last of", not after "every" or "some"`
- a field after `sorted by` that starts with `$params`, `$input` or a position: `for: "sorted by" reads a field of each item`
- a field after `sorted by` named like a `for` alias, without a dot: `for: "sorted by" reads a field of the item, not <name>: write ".<name>"`
- `, if any,` with a position: `for: "if any" can't go with a position`

Follows from:

- [sentence.path.index](#paths): how a position is written.
- [for.pick](semantics.md#for): which item is picked, how `sorted by` and `alphabetically` order the items, and that a second item that reads the first one's alias is picked again for each item of the first list.
- [sentence.resolve.clause](#where-a-name-resolves): the field after `sorted by` is the item's.
- [sentence.resolve.root](#where-a-name-resolves): a field of the picked item is read through its alias.
- [sentence.phrase.ignoring](#phrases), [sentence.for.pick.ignoring](#the-for-line): the `ignoring` words after `alphabetically`, and without it.

**[sentence.for.pick.ignoring]** The words of [sentence.phrase.ignoring](#phrases) after `sorted by` and its field, without `alphabetically`, MUST make the check written wrong, with the problem `for: "sorted by" can't take "ignoring case": to put text in order, write "sorted by <field> alphabetically ignoring case"`, where `ignoring case` stands for the words and `<field>` for the field, as written. The words only prepare text, and `alphabetically` is what puts text in order, so the policy alone shows what to write.

Follows from:

- [written_wrong.what_to_write](#written-wrong): a problem about words that can't go where they are written says what to write when the policy shows a change that keeps what they ask for.
- [for.pick.sorted_by](semantics.md#for): `alphabetically` orders strings, and without it the order reads numbers and times.

**[sentence.for.lookup]** An item MAY name one value: a path that ends with `named by <key>`, with nothing in front of it, then `as` and an alias. Its alias MUST stand for the one value the lookup finds, and never for each item of it. The key MAY read an earlier item's alias, and a later item MAY read this one. The lookup MUST end the item ([sentence.path.dynamic.end](#paths)), so a `whose` after the key MUST make the check written wrong with `for: a lookup names one value, so it takes no "whose"`, and an `if any` with `for: a lookup names one value, so it takes no "if any"`. An item whose lookup is written in brackets MUST make the check written wrong with `for: write the lookup with "named by", not brackets`, though [sentence.path.brackets](#paths) makes brackets the other spelling of `named by` on other lines. A path with no lookup at its end and nothing in front stays as [sentence.for.line](#the-for-line) says, and an item with a position in front picks an item of what the lookup finds ([sentence.for.pick](#the-for-line)).

Follows from:

- [sentence.for.line](#the-for-line): the shape of a `for` item.
- [sentence.path.dynamic](#paths), [sentence.path.dynamic.end](#paths): the key is the whole path after `named by`, and the lookup ends the item.
- [for.lookup](semantics.md#for): what the item reads and how it fails.
- [for.named_by](semantics.md#for): the key reads an alias given before it.
- [sentence.path.brackets](#paths): brackets are the other spelling of `named by` elsewhere.

Known gaps: [OPEN.md](OPEN.md#where-both-engines-differ-from-a-rule)

**[sentence.for.lookup.later]** The second item of a `for` line MAY be a lookup, whatever the first item is, a lookup included. Its path MAY start at the first item's alias, like `s.attestations named by $params.b as att`, or at `$params`, `$input`, a parent subject, a field of the subject or a part's alias. Its key MUST be read as [sentence.path.dynamic.first](#paths) says: its first name is what that name means in the same place, the first item's alias (a lookup's alias too, like `e.host` in `$params.hosts named by e.host as h`), a parent subject, a part's alias, a field of the subject, `$params` or `$input`, and each name after it is a field. Nothing follows the key ([sentence.path.dynamic.end](#paths)), so no field of the value is written after it: the alias is. A lookup MUST NOT be the second item when it reads an alias given after it, as [sentence.for.line](#the-for-line) says for any item, and a third item stays refused.

Follows from:

- [sentence.for.lookup](#the-for-line): the item and what it must not hold.
- [for.lookup.later](semantics.md#for): what a lookup after the first item reads and how it fails.

**[sentence.for.comma]** On a `for` line, a `, ` followed by `every`, `some` or a position MUST start the next item, because a value can't start with one of them, so a `, ` between values MUST NOT end an item.

**[sentence.for.assert]** A check with a `for` line MAY have several assertions, in a list under `assert` or joined with `and`, and they MUST be tried together for the items of the line.

Follows from:

- [sentence.assert.list](#the-shape-of-a-sentence): a list under `assert` and a line with `and` read the same.
- [for.try](semantics.md#for): with each alias standing for its item, an item passes when all the checks pass.

## The grammar

**[sentence.grammar]** [`sentences.abnf`](sentences.abnf) is the grammar, in ABNF as RFC 5234 writes it, of a check (`check`), a `for` line (`for-line`), a `from` line (`from-line`), and an example's `when` line (`when-line`) and `for` line (`example-for-line`). An implementation MUST parse these strings as it says, and where a phrase rule says otherwise, the grammar wins and the phrase rule is the one to fix. A run of spaces between two words MUST read as one space, and a list of values MAY be written with or without a space after each comma. What ABNF can't say is in the rules under Follows from.

Follows from:

- [when.for](#examples): an example's `for` line.
- [sentence.words](#words-a-field-cant-be-called), [sentence.for.alias](#the-for-line): a bare first key is never a word of the grammar, an alias is never one, nor `params` or `input`, and an alias is given once.
- [sentence.path.subject](#paths): what follows the subject's name, which the grammar can't tell from a field.
- [sentence.path.start](#paths), [sentence.for.scope](#the-for-line), [sentence.subject.own](#subjects): what a bare first key reads, by where the sentence is.
- [sentence.for.line](#the-for-line): a `for` line has two items at most.
- [sentence.phrase.aliases](#phrases), [sentence.phrase.one_of](#phrases), [sentence.print.canonical](#printing-the-sentence): `is`, `equals` and `is equal to` read the same, as do `is one of` and `is in`, and the report prints one spelling, with one space and `, `.
- [sentence.phrase.between](#phrases), [sentence.phrase.matches](#phrases): bounds out of order and an invalid regular expression are written wrong.

<!-- examples: sentence.grammar -->

**Examples**

| Check                 | Input                                  | Result    |
|-----------------------|----------------------------------------|-----------|
| `x  is   "a"`         | `{"things": [{"id": "t1", "x": "a"}]}` | satisfied |
| `x is one of "a","b"` | `{"things": [{"id": "t1", "x": "a"}]}` | satisfied |

<!-- end examples -->

**[sentence.ends]** Whitespace at either end of a sentence, a `for` line, a `from` line, or the path of an `identified_by` or a part, MUST be dropped before it's read, so a YAML block like `assert: |`, which ends in a newline, reads as the sentence it holds. Whitespace is every character Unicode gives the `White_Space` property: tab, line feed, vertical tab, form feed, carriage return and space (U+0009 to U+000D and U+0020), next line (U+0085), no-break space (U+00A0), ogham space mark (U+1680), the spaces from en quad to hair space (U+2000 to U+200A), line separator (U+2028), paragraph separator (U+2029), narrow no-break space (U+202F), medium mathematical space (U+205F) and ideographic space (U+3000). A byte order mark (U+FEFF) and a zero-width space (U+200B) aren't whitespace, so a sentence that starts with one MUST be written wrong. Inside a sentence only spaces separate words, so a sentence with a tab or a no-break space between two words MUST be written wrong too.

Follows from:

- [sentence.written_wrong.slot](#written-wrong): a sentence that doesn't parse is written wrong.
- [text.surrounding_spaces](semantics.md#text-ignoring-case-and-surrounding-spaces): `ignoring surrounding spaces` drops the same characters.

## Phrases

Each form of a phrase is a plain pattern: fixed words with gaps, and a negated form is a form of its own. An implementation matches them its own way. In Rego that's one regular expression per form, matched with `regex.find_all_string_submatch_n`, as `ergo.rego` does. No library or notation is needed.

The gaps:

| gap                | holds                                                                                                          |
| ------------------ | -------------------------------------------------------------------------------------------------------------- |
| `<path>`           | a path. On the left of a comparison, also a `count of`, a `sum of` or terms joined with `plus`                 |
| `<value>`          | one value: text in quotes, a number, `true`, `false` or `null`                                                 |
| `<values>`         | one or more values separated by `, `                                                                           |
| `<value or field>` | a value, or a path, or terms joined with `plus`. See [sentence.value.path](#values) for how to tell them apart |
| `<list>`           | values separated by `, `, or a path to a list                                                                  |
| `<number>`         | a number                                                                                                       |
| `<type>`           | `list`, `string`, `number`, `boolean` or `object`                                                              |

"Missing", "`null`" and "wrong type" say what a check does when a value it reads is in that state. Everything a phrase reads fails that way, the path on the right and any reference included. Every failure that isn't `value` makes a filter fail the requirement instead of ruling the subject out.

**[sentence.phrase.is]** The forms are `<path> is <value>`, `<path> equals <field>`, `<path> is not <value>` and `<path> does not equal <field>`. `is`, `equals` and `is equal to` MUST read the same, and so MUST `is not` and `does not equal`. The check MUST pass when the field equals, or doesn't equal, what's on the right, as [value.equal](semantics.md#values) says. A missing field MUST fail it as `absent`. A `null` field MUST pass `is null` and fail every other form as `null`. A field of the wrong type MUST fail it as `unusable`, whatever is on the right, so a `whose` can't rule a subject out on a field of the wrong type, but `is null` on a field that's there MUST fail as `value`, because nothing else has the type of `null`. `is not null` MUST be written wrong, with `"is not null" is written "exists"`, because it could only fail: a field that's there and isn't `null` is a different type from `null`. The report SHOULD print `is` and `is not` before a value, and `equals` and `does not equal` before a field, so a field on the right side shows as one: `environment is "prod"`, `subject_digest equals fingerprint`, `approver.username does not equal author`.

Follows from:

- [value.equal](semantics.md#values): when two values are equal.
- [sentence.value.path](#values): what is a value and what is a field on the right.
- [sentence.print.canonical](#printing-the-sentence): the report prints one spelling of each phrase.

Known gaps: [OPEN.md](OPEN.md#where-ergorego-and-the-rust-engine-differ)

<!-- examples: sentence.phrase.is -->

**Examples**

| Check       | Input                                  | Result                             |
|-------------|----------------------------------------|------------------------------------|
| `x is "a"`  | `{"things": [{"id": "t1", "x": "b"}]}` | value, x is "b"                    |
| `x is "a"`  | `{"things": [{"id": "t1", "x": 5}]}`   | unusable, x is 5, which isn't text |
| `x is null` | `{"things": [{"id": "t1", "x": 0}]}`   | value, x is 0                      |

<!-- end examples -->

**[sentence.phrase.within]** The forms are `<path> is <value> within <number>`, `<path> equals <field> within <number>`, `<path> is not <value> within <number>` and `<path> does not equal <field> within <number>`, and the number is 0 or more. The check MUST pass when the two numbers are at most that far apart, or, with `is not` and `does not equal`, more than that far apart. The gap MUST be worked out exactly on the decimals, as [value.number](semantics.md#values) says of every comparison. For numbers outside the range value.number covers, the gap is as value.number allows. A written value before `within` that isn't a number MUST be written wrong, with `"within" only compares numbers`, because the check could only fail. Every form MUST fail as `absent` on a missing field, as `null` on a `null` one and as `unusable` on one of the wrong type, so `is not 3 within 1` never passes on a string or on a field that isn't there.

Follows from:

- [value.number](semantics.md#values): numbers are compared on every digit, and an implementation that can't fails the check as `unusable`.
- [compare.within](semantics.md#compare): what the forms read into.

<!-- examples: sentence.phrase.within -->

**Examples**

| Check                   | Input                                    | Result                                   |
|-------------------------|------------------------------------------|------------------------------------------|
| `x is 100 within 0.5`   | `{"things": [{"id": "t1", "x": 100.6}]}` | value, x is 100.6                        |
| `x is not 3 within 0.5` | `{"things": [{"id": "t1", "x": "3"}]}`   | unusable, x is "3", which isn't a number |
| `x is not 3 within 0.5` | `{"things": [{"id": "t1"}]}`             | absent, x is missing                     |

<!-- end examples -->

**[sentence.phrase.date_time]** A sentence that is a path, `is` or `is not`, `a` or `an`, and then `date`, `time` or `date or time`, like `due is a date` or `due is not a date or time`, MUST be read into [`has_date_time`](semantics.md#has_date_time-and-lacks_date_time) and, after `is not`, into `lacks_date_time`, with the kind `date`, `time` or `date_time`. Either article MUST be accepted, as in [sentence.phrase.type](#phrases), and the report prints `a`. `date` and `time` aren't JSON types, so they come after `is a` only as these words and never as a `<type>`. Any other word or order after `is a`, like a plural, a missing word after `or`, a third word or `datetime`, MUST be written wrong, with `doesn't parse`, as an unknown word after `is a` is.

Follows from:

- [sentence.phrase.type](#phrases): the articles, and the way `is not` is read.
- [sentence.written_wrong.slot](#written-wrong): a sentence that doesn't parse.

<!-- examples: sentence.phrase.date_time -->

**Examples**

| Check          | Input                                           | Result    |
|----------------|-------------------------------------------------|-----------|
| `x is an date` | `{"things": [{"id": "t1", "x": "2026-12-21"}]}` | satisfied |

<!-- end examples -->

**[sentence.phrase.ignoring]** A phrase that [text.ignoring](semantics.md#text-ignoring-case-and-surrounding-spaces) lets take them, and `sorted by` with `alphabetically` on a `for` line, MAY end with the words `ignoring case`, `ignoring surrounding spaces` or `ignoring case and surrounding spaces`, in that order only. After `sorted by`, the words MUST come after `alphabetically` and before `as`. `ignoring surrounding spaces and case` MUST be written wrong, with the problem `"ignoring surrounding spaces and case" is written "ignoring case and surrounding spaces"`. The report SHOULD print the words after the phrase.

Follows from:

- [text.ignoring](semantics.md#text-ignoring-case-and-surrounding-spaces): which phrases take the words.
- [text.ignoring.prepared](semantics.md#text-ignoring-case-and-surrounding-spaces): how the values are prepared, written out or read from a path.
- [text.not_text](semantics.md#text-ignoring-case-and-surrounding-spaces): a value that is missing, `null` or not text fails the check, on either side.
- [sentence.phrase.ignoring.steps](#phrases): a list read from a path after the words.
- [sentence.phrase.ignoring.phrases](#phrases), [sentence.phrase.ignoring.sides](#phrases), [sentence.for.pick.ignoring](#the-for-line): the phrases and the sides that can't take the words.

**[sentence.phrase.ignoring.steps]** With the words `ignoring case`, `ignoring surrounding spaces` or `ignoring case and surrounding spaces`, a list read from a path after `is in`, `is one of`, `is not in`, `is not one of`, `contains all of`, `contains none of`, `contains some of` or `does not contain all of` MUST have one step at most, where each name, key, position and `named by` step counts, `it` and a part's name included, and `$input` and `$params` don't. This depends only on what is written, never on the input. Such a list read from a path of more than one step MUST be written wrong, with the problem `"is in" can't take "ignoring case" yet`, where `ignoring case` stands for the words written and `is in` for the phrase as written, but `is in` after `is one of` and `is not in` after `is not one of`. Any other path after the words MUST be read whatever its steps.

Follows from:

- [sentence.phrase.ignoring](#phrases): the words, and the phrases that take them.
- [text.ignoring.walks](semantics.md#text-ignoring-case-and-surrounding-spaces): only a list that a path can walk has the limit.

**[sentence.phrase.ignoring.phrases]** With the words `ignoring case`, `ignoring surrounding spaces` or `ignoring case and surrounding spaces` after a phrase that [text.ignoring](semantics.md#text-ignoring-case-and-surrounding-spaces) doesn't list, like `is at least`, `is before` or `matches`, the words MUST be written wrong, with the problem `"is at least" can't take "ignoring case"`, where `is at least` stands for the phrase and `ignoring case` for the words, as written. The words after `within` MUST be written wrong too, and the problem SHOULD be `"within" can't take "ignoring case"`. No other words keep what the words ask for there, so these problems SHOULD say no more.

Follows from:

- [sentence.phrase.ignoring](#phrases): the words, and the phrases that take them.
- [written_wrong.what_to_write](#written-wrong): a problem says what to write when the policy shows a change that keeps what the words ask for.

**[sentence.phrase.ignoring.sides]** With the words `ignoring case`, `ignoring surrounding spaces` or `ignoring case and surrounding spaces`, a written value that isn't text, and a `plus`, `count of` or `sum of` on either side, MUST be written wrong, and their problems MUST be `"ignoring case" takes text`, and `"ignoring case" can't take a "count of", a "sum of" or a "plus"` on the right or `"ignoring case" can't follow a "count of", a "sum of" or a "plus"` on the left, where `ignoring case` stands for the words written.

Follows from:

- [sentence.phrase.ignoring](#phrases): the words, and the phrases that take them.

**[sentence.phrase.one_of]** The forms are `<path> is one of <values>`, `<path> is not one of <values>`, `<path> is in <path>` and `<path> is not in <path>`. `is one of` and `is in` MUST read the same, and so MUST their negated forms, so either can take written values or a path. The check MUST pass when the field equals one of the values, or none of them. Both forms MUST fail as `absent` on a missing field, as `null` on a `null` one, even when the values include `null`, and as `unusable` on one of the wrong type. The values have one type, leaving `null` aside, so written values of more than one type MUST be written wrong, with `values of mixed types`, and a list read from a path whose values have more than one type MUST fail the check as `unusable`. An empty list can't be written. A list read from a path that isn't a list MUST fail the check as `unusable`, and an empty one MUST fail `is in` as `value` and pass `is not in`. The report SHOULD print `is one of` before written values and `is in` before a path, usually `$params`: `type is one of "development", "test"`, `author is in $params.external_contributors`.

Follows from:

- [in.values](semantics.md#in), [in.pass](semantics.md#in), [in.fail](semantics.md#in): what `is one of` and `is in` read into.
- [not_in.pass](semantics.md#not_in), [not_in.fail](semantics.md#not_in): what `is not one of` and `is not in` read into.

<!-- examples: sentence.phrase.one_of -->

**Examples**

| Check                   | Input                                                          | Result                                         |
|-------------------------|----------------------------------------------------------------|------------------------------------------------|
| `x is one of "a", null` | `{"things": [{"id": "t1", "x": null}]}`                        | null, x is null                                |
| `x is in $params.k`     | `{"things": [{"id": "t1", "x": "a"}]}`<br>params: `{"k": []}`  | value, x is "a", and $params.k is []           |
| `x is in $params.k`     | `{"things": [{"id": "t1", "x": "a"}]}`<br>params: `{"k": "a"}` | unusable, $params.k is "a", which isn't a list |

<!-- end examples -->

**[sentence.phrase.exists]** The forms are `<path> exists` and `<path> does not exist`. They read into [`present`](semantics.md#present) and [`missing`](semantics.md#missing), and MUST pass and fail as those rules say. Mostly, a field that's missing or `null` fails `exists` with `value` and passes `does not exist`, and any value that's there passes `exists`, whatever its type. A path into params that weren't given fails both as `absent`, and a parent that can't hold the field fails both with the cause the path gives, like `unusable`.

Follows from:

- [present.pass](semantics.md#present), [present.missing](semantics.md#present), [present.no_params](semantics.md#present), [present.other](semantics.md#present): what `exists` passes and fails.
- [missing.pass](semantics.md#missing), [missing.fail](semantics.md#missing): what `does not exist` passes and fails.

<!-- examples: sentence.phrase.exists -->

**Examples**

| Check        | Input                                    | Result                                    |
|--------------|------------------------------------------|-------------------------------------------|
| `x exists`   | `{"things": [{"id": "t1", "x": false}]}` | satisfied                                 |
| `x exists`   | `{"things": [{"id": "t1", "x": null}]}`  | value, x is null                          |
| `x.y exists` | `{"things": [{"id": "t1", "x": "a"}]}`   | unusable, x is "a", which isn't an object |

<!-- end examples -->

**[sentence.phrase.empty]** The forms are `<path> is empty` and `<path> is not empty`. `is empty` MUST pass on an empty list and an empty string, and `is not empty` on a list with an item or a string with a character. Both MUST fail as `absent` on a missing field, as `null` on a `null` one, and as `unusable` on the wrong type: a number, a boolean or an object. They read into [`empty_string_or_list`](semantics.md#empty_string_or_list-and-not_empty_string_or_list), which takes both types. When the type matters, a policy says it with [sentence.phrase.type](#phrases): `is a non-empty string`, or `is a list` as a second check.

Follows from:

- [empty_string_or_list.pass](semantics.md#empty_string_or_list-and-not_empty_string_or_list), [empty_string_or_list.fail](semantics.md#empty_string_or_list-and-not_empty_string_or_list): what the forms pass and fail.

<!-- examples: sentence.phrase.empty -->

**Examples**

| Check            | Input                                  | Result                                        |
|------------------|----------------------------------------|-----------------------------------------------|
| `x is empty`     | `{"things": [{"id": "t1", "x": "a"}]}` | value, x is "a"                               |
| `x is empty`     | `{"things": [{"id": "t1", "x": {}}]}`  | unusable, x is {}, which isn't text or a list |
| `x is not empty` | `{"things": [{"id": "t1", "x": []}]}`  | value, x is []                                |

<!-- end examples -->

**[sentence.phrase.type]** The forms are `<path> is a <type>`, `<path> is an <type>`, `<path> is a non-empty string`, `<path> is not a <type>`, `<path> is not an <type>` and `<path> is not a non-empty string`. The check MUST pass when the field has that JSON type, or, after `is not`, has another one. Either article MUST be accepted, and the report SHOULD print `an` before `object` and `a` before the rest. `is a non-empty string` reads into [`non_empty_string`](semantics.md#non_empty_string): a string with at least one character. `is not a <type>` reads into [`lacks_type`](semantics.md#lacks_type) and `is not a non-empty string` into [`not_non_empty_string`](semantics.md#not_non_empty_string), which passes on an empty string and on any other value that isn't a string with a character in it. Every form MUST fail as `absent` on a missing field and as `null` on a `null` one, so `x is not a string` doesn't pass on a field that isn't there or is `null`. The wrong type MUST fail it as `value`, because checking the type is the phrase's job.

Follows from:

- [has_type.pass](semantics.md#has_type), [has_type.fail](semantics.md#has_type), [lacks_type.pass](semantics.md#lacks_type), [lacks_type.fail](semantics.md#lacks_type): what `is a <type>` and `is not a <type>` pass and fail.
- [non_empty_string.pass](semantics.md#non_empty_string), [non_empty_string.fail](semantics.md#non_empty_string), [not_non_empty_string.pass](semantics.md#not_non_empty_string), [not_non_empty_string.fail](semantics.md#not_non_empty_string): the same for `is a non-empty string` and `is not a non-empty string`.

<!-- examples: sentence.phrase.type -->

**Examples**

| Check                     | Input                                | Result               |
|---------------------------|--------------------------------------|----------------------|
| `x is a non-empty string` | `{"things": [{"id": "t1", "x": 5}]}` | value, x is 5        |
| `x is a non-empty string` | `{"things": [{"id": "t1"}]}`         | absent, x is missing |

<!-- end examples -->

**[sentence.phrase.contains]** The forms are `<path> contains <value or field>` and `<path> does not contain <value or field>`. The check MUST pass when the field is a list that holds the value, or doesn't. The value is one value and a path to it never walks a list, so a list it reads MUST be looked for as one item, as [contains.value](semantics.md#includes-and-excludes) says. To look for each value of a list, a policy writes `contains all of`, `contains some of` or `contains none of`. Both forms MUST fail as `absent` on a missing field, as `null` on a `null` one and as `unusable` on one that isn't a list. They MUST fail as `unusable` too when the list's items and the value have more than one type, leaving `null` aside, so a number held as text in the list can't rule a subject out. `does not contain` MUST pass on an empty list.

Follows from:

- [contains.value](semantics.md#includes-and-excludes), [contains.pass](semantics.md#includes-and-excludes), [contains.fail](semantics.md#includes-and-excludes): what the forms read into, pass and fail.

<!-- examples: sentence.phrase.contains -->

**Examples**

| Check                    | Input                                    | Result                                              |
|--------------------------|------------------------------------------|-----------------------------------------------------|
| `x contains "a"`         | `{"things": [{"id": "t1", "x": "a"}]}`   | unusable, x is "a", which isn't a list              |
| `x contains 1`           | `{"things": [{"id": "t1", "x": ["1"]}]}` | unusable, x is ["1"], which isn't a list of numbers |
| `x does not contain "a"` | `{"things": [{"id": "t1", "x": []}]}`    | satisfied                                           |

<!-- end examples -->

**[sentence.phrase.contains_all]** The forms are `<path> contains all of <list>`, `<path> contains none of <list>`, `<path> contains some of <list>` and `<path> does not contain all of <list>`. The check MUST pass when the field is a list that holds every value, or none of them, or at least one of them, or lacks at least one of them. `contains some of` is the opposite of `contains none of`, and `does not contain all of` of `contains all of`, but each MUST fail as the others do, so a missing, `null` or wrong-typed field never passes one by being the opposite of another. A field that's missing, `null`, not a list or of the wrong type MUST fail as [sentence.phrase.contains](#phrases) says. Written values of more than one type MUST be written wrong, with `values of mixed types`, and a list read from a path whose values have more than one type MUST fail the check as `unusable`. An empty list can't be written in the sentence, and one read from a path MUST fail the check as `unusable`, because it would pass every list. `contains "a", "b"` on its own MUST be written wrong, because it could mean all of them or any of them, so a list always takes `all of`, `none of` or `some of`.

Follows from:

- [contains.pass](semantics.md#includes-and-excludes), [contains.fail](semantics.md#includes-and-excludes): what `contains all of` and `contains none of` pass and fail.
- [contains_some.values](semantics.md#includes_some-and-not_includes_all), [contains_some.pass](semantics.md#includes_some-and-not_includes_all), [contains_some.fail](semantics.md#includes_some-and-not_includes_all): the same for `contains some of` and `does not contain all of`.

<!-- examples: sentence.phrase.contains_all -->

**Examples**

| Check                         | Input                                                           | Result                                                                |
|-------------------------------|-----------------------------------------------------------------|-----------------------------------------------------------------------|
| `x contains all of "b", "a"`  | `{"things": [{"id": "t1", "x": ["a"]}]}`                        | value, x is ["a"]                                                     |
| `x contains all of $params.k` | `{"things": [{"id": "t1", "x": ["a"]}]}`<br>params: `{"k": []}` | unusable, $params.k is [], which isn't a list with at least one value |
| `x contains none of "a", "b"` | `{"things": [{"id": "t1", "x": []}]}`                           | satisfied                                                             |

<!-- end examples -->

**[sentence.phrase.matches]** The forms are `<path> matches <list>` and `<path> does not match <list>`. The check MUST pass when the field is a string that at least one of the regular expressions matches, or none of them. They aren't anchored. Both forms MUST fail as `absent` on a missing field, as `null` on a `null` one and as `unusable` on one that isn't a string. A pattern that isn't a valid regular expression MUST be written wrong when it's in the sentence, with `invalid pattern <pattern>`, and MUST fail the check as `unusable` when it's read from a path.

Follows from:

- [patterns.syntax](semantics.md#matches_any-and-not_matches_any): what a valid regular expression is.
- [patterns.list](semantics.md#matches_any-and-not_matches_any), [patterns.pass](semantics.md#matches_any-and-not_matches_any), [patterns.fail](semantics.md#matches_any-and-not_matches_any): what the forms read into, pass and fail.

<!-- examples: sentence.phrase.matches -->

**Examples**

| Check                  | Input                                               | Result                             |
|------------------------|-----------------------------------------------------|------------------------------------|
| `x matches "^a"`       | `{"things": [{"id": "t1", "x": 5}]}`                | unusable, x is 5, which isn't text |
| `x matches "^a", "^b"` | `{"things": [{"id": "t1", "x": "cde"}]}`            | value, x is "cde"                  |
| `x matches "svc_"`     | `{"things": [{"id": "t1", "x": "my_svc_account"}]}` | satisfied                          |

<!-- end examples -->

**[sentence.phrase.field]** The thing after `is one of`, `is in`, `contains`, `does not contain`, `contains all of`, `contains none of`, `contains some of`, `does not contain all of`, `matches` and `does not match` MAY be a field as well as written values or a `$params` or `$input` path: `files contains all of gap_files`, `tested_by is in reviewers`, `$input.artifact.developers does not contain tested_by`. The field MUST be read like any field on the right of `is at least`. The row's `passed` and `cause` MUST be what the same sentence gives with the list read from `$params` holding the same value, whatever that value and the field are. The field is read for each row, so it MUST be in the row's `inputs` after the left side, as the right side of a `compare` is, and it isn't in `$refs`.

Follows from:

- [sentence.resolve.root](#where-a-name-resolves), [sentence.resolve.clause](#where-a-name-resolves): where a name on the right of a phrase is read.
- [compare.list](semantics.md#compare): what the sentences read into when what follows is a field.
- [compare.inputs](semantics.md#compare): a comparison's row lists the left side, then the right side.

**[sentence.operand.followed_by]** The right side of `is`, `equals`, `is not`, `does not equal`, `starts with`, `ends with`, `does not start with`, `does not end with`, `contains`, `does not contain`, `is alphabetically before`, `is alphabetically after`, `is alphabetically on or before` and `is alphabetically on or after` MAY be text joined from pieces, like `<path> is <piece> followed by <piece>`. A piece is a written string or a field, and `followed by` goes between two of them, as many times as needed. Text joined from pieces MAY stand in an assertion, and in one under a `for` line, where a piece can be the alias. The report SHOULD print text joined from pieces as written: `rego.spec is "v" followed by tag.version`.

Follows from:

- [sentence.operand.followed_by.join](#phrases): how the pieces are joined.
- [sentence.operand.followed_by.written_wrong](#phrases): where `followed by` is written wrong.
- [compare.join.inputs](semantics.md#compare): the row's `inputs` list the left side, then each piece that is a path, in order.
- [compare.join.message](semantics.md#compare): what the message names when a piece can't be used.

Known gaps: [OPEN.md](OPEN.md#where-ergorego-and-the-rust-engine-differ)

**[sentence.operand.followed_by.join]** The pieces MUST be joined in the order written, with nothing between them, and the sentence MUST ask what the phrase asks of the joined text. A right side of one piece is what it was, and there is no `preceded by`. A quoted string that holds the words `followed by` is one piece.

Follows from:

- [compare.join](semantics.md#compare): what each piece reads and how the text is joined.

**[sentence.operand.followed_by.written_wrong]** Each of these uses of `followed by` MUST be written wrong, with its problem:

- a written piece that isn't a string: `"followed by" takes text`;
- `followed by` after `within`, an order phrase or a time phrase: `"within" can't take "followed by"` or `"<phrase>" can't take "followed by"`;
- after a `count of`, a `sum of`, a `plus` or an elapsed time: `"followed by" can't follow a "count of", a "sum of" or a "plus"`;
- a piece that holds a `plus` or a `count of`: `"followed by" can't take a "count of", a "sum of" or a "plus"`;
- after `every` or `some`, in a `whose` and in a `from` line: `"followed by" isn't supported yet after "every" or "some", or in a "whose"`.

**[sentence.phrase.starts]** The forms are `<path> starts with <value or field>`, `<path> ends with <value or field>`, `<path> does not start with <value or field>` and `<path> does not end with <value or field>`. Both sides are strings, and a written value that isn't one MUST be written wrong, with `"<phrase>" takes text`, because the check could only fail. Every form MUST fail as `absent` on a missing field, as `null` on a `null` one and as `unusable` on one that isn't a string. So `x does not start with "a"` doesn't pass on a number or on a field that isn't there, and fails with `value` only when `x` is a string that starts with it.

Follows from:

- [compare.text](semantics.md#compare): what the forms read into, pass and fail.

<!-- examples: sentence.phrase.starts -->

**Examples**

| Check             | Input                                               | Result                           |
|-------------------|-----------------------------------------------------|----------------------------------|
| `x starts with p` | `{"things": [{"id": "t1", "x": "ab", "p": null}]}`  | null, p is null                  |
| `x starts with p` | `{"things": [{"id": "t1", "x": "ab", "p": ""}]}`    | satisfied                        |
| `x starts with p` | `{"things": [{"id": "t1", "x": "ab", "p": "abc"}]}` | value, x is "ab", and p is "abc" |

<!-- end examples -->

**[sentence.phrase.order]** The forms are `<path> is at least <value or field>`, `<path> is at most <value or field>`, `<path> is more than <value or field>` and `<path> is less than <value or field>`. Both sides are numbers. Two strings MUST fail as `unusable`, even when they hold numbers, because as text a number would be ordered by its characters and not by its value: [sentence.phrase.alphabetical](#phrases) compares text, and [sentence.phrase.time](#phrases) compares times. A written value that isn't a number MUST be written wrong, with `"<phrase>" takes a number`, because the check could only fail. Every form MUST fail as `absent` on a missing field, as `null` on a `null` one and as `unusable` on anything else.

Follows from:

- [compare.pass](semantics.md#compare), [compare.fail](semantics.md#compare): what the forms read into, pass and fail.

<!-- examples: sentence.phrase.order -->

**Examples**

| Check             | Input                                             | Result                                                                        |
|-------------------|---------------------------------------------------|-------------------------------------------------------------------------------|
| `x is at least 5` | `{"things": [{"id": "t1", "x": 4}]}`              | value, x is 4                                                                 |
| `x is at least 5` | `{"things": [{"id": "t1", "x": "5"}]}`            | unusable, x is "5", which isn't a number                                      |
| `x is at least y` | `{"things": [{"id": "t1", "x": "9", "y": "80"}]}` | unusable, x is "9", which isn't a number, and y is "80", which isn't a number |

<!-- end examples -->

**[sentence.phrase.alphabetical]** The forms are `<path> is alphabetically before <value or field>`, `<path> is alphabetically after <value or field>`, `<path> is alphabetically on or before <value or field>` and `<path> is alphabetically on or after <value or field>`. Both sides are strings, and the check MUST compare them code point by code point, so an uppercase ASCII letter comes before a lowercase one. A string isn't alphabetically before or after itself, and it is on or before and on or after itself. A written value that isn't a string MUST be written wrong, with `"<phrase>" takes text`. Every form MUST fail as `absent` on a missing field, as `null` on a `null` one and as `unusable` on one that isn't a string. A locale's order isn't the same in every runtime, so it isn't offered.

Follows from:

- [compare.alphabetical](semantics.md#compare): what the forms read into, pass and fail.

<!-- examples: sentence.phrase.alphabetical -->

**Examples**

| Check                           | Input                                            | Result                             |
|---------------------------------|--------------------------------------------------|------------------------------------|
| `x is alphabetically after "a"` | `{"things": [{"id": "t1", "x": "a"}]}`           | value, x is "a"                    |
| `x is alphabetically after "a"` | `{"things": [{"id": "t1", "x": 5}]}`             | unusable, x is 5, which isn't text |
| `x is alphabetically before y`  | `{"things": [{"id": "t1", "x": "Z", "y": "a"}]}` | satisfied                          |

<!-- end examples -->

**[sentence.phrase.between]** The forms are `<path> is between <value> and <value>` and `<path> is not between <value> and <value>`. `is between` MUST pass on a number from the first to the second, both included, and `is not between` on a number below the first or above the second. The bounds are numbers, and the first isn't above the second, or the sentence MUST be written wrong. Both forms MUST fail as `absent` on a missing field, as `null` on a `null` one and as `unusable` on one that isn't a number. After a `count of`, a `sum of`, a `plus` or an elapsed time, they MUST read the number those work out. The `and` after the first bound belongs to `between`, so `whose qty is between 1 and 5 and whose kind is "a"` has two conditions. An implementation that splits `whose` on ` and ` has to skip the one after `between <value>`.

Follows from:

- [range.pass](semantics.md#range), [range.fail](semantics.md#range), [outside_range.pass](semantics.md#outside_range), [outside_range.fail](semantics.md#outside_range): what the forms read into, pass and fail.
- [tally.between](semantics.md#counts-and-sums-in-sentences), [tally.not_between](semantics.md#counts-and-sums-in-sentences): the forms after a number that is worked out.

<!-- examples: sentence.phrase.between -->

**Examples**

| Check                      | Input                                  | Result                                   |
|----------------------------|----------------------------------------|------------------------------------------|
| `x is between 1 and 5`     | `{"things": [{"id": "t1", "x": 5.0}]}` | satisfied                                |
| `x is between 1 and 5`     | `{"things": [{"id": "t1", "x": "3"}]}` | unusable, x is "3", which isn't a number |
| `x is not between 1 and 5` | `{"things": [{"id": "t1", "x": 1}]}`   | value, x is 1                            |

<!-- end examples -->

**[sentence.phrase.time]** The forms are `<path> is before <value or field>`, `<path> is after <value or field>`, `<path> is on or after <value or field>` and `<path> is on or before <value or field>`. Both sides are times in the same format, both RFC 3339 strings, both dates or both numbers, as [`compare_time`](semantics.md#compare_time) does. A date and an RFC 3339 string MUST fail as `unusable`, because a date doesn't say in which time zone it starts, and a string that isn't a time as [time.format](semantics.md#compare_time) says MUST fail the check rather than be compared as text. Every form MUST fail as `absent` on a missing field, as `null` on a `null` one and as `unusable` on one of the wrong type or format. A written value that isn't a time as [time.format](semantics.md#compare_time) says, `null` included, MUST be written wrong, with `"<phrase>" takes a time or a number`, because the check could only fail. `is on or after` replaces `is not before`, a double negative.

Follows from:

- [time.format](semantics.md#compare_time), [time.pass](semantics.md#compare_time), [time.fail](semantics.md#compare_time): what the forms read into, pass and fail.

<!-- examples: sentence.phrase.time -->

**Examples**

| Check                                     | Input                                                               | Result                                                                          |
|-------------------------------------------|---------------------------------------------------------------------|---------------------------------------------------------------------------------|
| `opened is before "2024-01-01T00:00:01Z"` | `{"things": [{"id": "t1", "opened": "2024-01-01T01:00:01+01:00"}]}` | value, opened is "2024-01-01T01:00:01+01:00"                                    |
| `opened is before "2024-01-01T00:00:01Z"` | `{"things": [{"id": "t1", "opened": "yesterday"}]}`                 | unusable, opened is "yesterday", which isn't a time                             |
| `opened is after 100`                     | `{"things": [{"id": "t1", "opened": "2024-01-01T00:00:00Z"}]}`      | unusable, opened is "2024-01-01T00:00:00Z", which isn't a time written like 100 |

<!-- end examples -->

**[sentence.phrase.aliases]** The form `<path> is equal to <value or field>` MUST read as `is` before a value and as `equals` before a field, and the report SHOULD print it as one of them. With it in the grammar, every sentence in the corpus still has exactly one reading.

Follows from:

- [sentence.phrase.is](#phrases): what `is` and `equals` mean, and how the report prints them.

<!-- examples: sentence.phrase.aliases -->

**Examples**

| Check               | Input                                        | Result    |
|---------------------|----------------------------------------------|-----------|
| `x is equal to "a"` | `{"things": [{"id": "t1", "x": "a"}]}`       | satisfied |
| `x is equal to y`   | `{"things": [{"id": "t1", "x": 1, "y": 1}]}` | satisfied |

<!-- end examples -->

## Written wrong

**[sentence.written_wrong.slot]** A sentence that doesn't parse MUST be written wrong, as any check that can't be read into the model is. Its problem SHOULD name the slot, what it expected there and the column, counting from 1. These problems MUST be:

- a quote that isn't closed: `unclosed quote at column <n>`, the column of the quote
- a path with nothing after it: `nothing after the path at column <n>: expected a phrase, like "is" or "exists"`, the column after the path
- `within` with no number after it: `"within" needs a number after it`
- a second `every` or `some` in one sentence: `two quantifiers in one sentence: put them on a for line`

Follows from:

- [written_wrong](semantics.md#the-model-of-a-check), [well_formed](semantics.md#requirements): a check that can't be read makes the `$well_formed` row fail, and the requirement gets no other row.
- [written_wrong.row](#written-wrong): how the `$well_formed` row lists the problem.
- [sentence.value.scalar](#values): the problems of a number out of range or with too many digits.
- [sentence.path.brackets](#paths): the problem of a position too large.
- [sentence.every.if_any](#every-some-and-whose): the problem of `if any` with `some`.

**[sentence.written_wrong.self]** A sentence that compares a path with itself MUST be written wrong, because it could only pass or only fail. That's `is`, `equals`, `is not` or `does not equal` a field, with or without `within`, the order and time phrases, `starts with`, `ends with`, `does not start with`, `does not end with` and the alphabetical phrases, when the field on the right is read from the same place as the path, in an assertion or a `whose`. `contains`, `is in` and a right side with `plus` MUST NOT be written wrong this way. A line MUST list this problem only when it has no other, or when its other problems are all `unknown name $<word>`. The problem MUST be:

- in an assertion: `<path> is compared with itself`
- in a `whose`: `<path> is compared with itself, because in a "whose" it's read from the item: to read the subject's <path>, write "<subject>.<path>"`, where `<subject>` is the subject's name, and it ends before `: to read` when that name would need double quotes or the requirement has no subject
- in a `from` line's conditions: `whose: <path> is compared with itself`

Follows from:

- [sentence.resolve.root](#where-a-name-resolves): after `every` or `some`, the right side reads the subject, so the same name there is another place, with or without a dot.
- [sentence.for.line](#the-for-line), [sentence.check](#the-shape-of-a-sentence), [sentence.any_of.written_wrong](#the-shape-of-a-sentence): what goes in front of a problem on a `for` line, on a line of a list and in an `any_of` option.

**[written_wrong.row]** The fields and checks of these four groups that are written wrong MUST be listed in the `inputs` of the requirement's `$well_formed` row, after `count(checks)` and `require`, in this order:

1. the requirement's own fields
2. the fields of its subjects, named `subjects.<subject>.<field>`, like `subjects.deployment.from`
3. its checks, named `checks.<name>`
4. an `ergo_spec`, `description` or `meta` of the policy written wrong, named `policy ergo_spec`, `policy description` or `policy meta`, and each top-level field the policy doesn't take, named `policy` and the field's name, like `policy test`

Each group MUST be sorted by name as the report writes it, quotes and escapes included, by code point, and each input MUST hold the list of what's wrong, sorted.

Follows from:

- [written_wrong](semantics.md#the-model-of-a-check), [well_formed](semantics.md#requirements): what is written wrong makes the `$well_formed` row fail, and its first two inputs.
- [policy.unknown_fields](#policies): how the name of a top-level field the policy doesn't take is written.

Known gaps: in OPEN.md, [where ergo.rego and the Rust engine differ](OPEN.md#where-ergorego-and-the-rust-engine-differ) and [differs from the general rules](OPEN.md#differs-from-the-general-rules)

**[written_wrong.quotes]** A problem SHOULD put in double quotes each word of the grammar it names and each example of what to write, like `expected a phrase, like "is" or "exists"`. So an `identified_by` written wrong says `identified_by is a path, like "id" or "build.number", or "its location", "its position" or "its value"`, and `some approvers, if any, is not empty` says `"if any" can't go with "some"`.

**[written_wrong.what_to_write]** A problem that says a field is missing, empty or not an object SHOULD go on to say what to write there. A problem that says words can't go where they are written SHOULD say what to write too when the policy alone shows a change that keeps what the words ask for. When it shows none, this rule adds nothing, and the problem says what its own rule says. An example, in quotes, comes only from the policy or the engine, like a subject's name or the spec version, or shows only the shape of what to write, like "build.number" for a path. So a requirement with no `checks` says `checks: missing: write at least one check, a name and then a sentence`, and a subject written `loan: loans` says `subjects.loan: not an object: write "from" and "identified_by" under it, like "from: loans"`, with the text written put back as a `from` line, in double quotes and escaped as [message.print](semantics.md#messages) escapes text, never cut. When the subject is a number, a boolean or a list, the problem ends before `, like`.

**[written_wrong.subject]** A requirement whose `subject` isn't in `subjects` MUST list `subject` with one of these problems, where `<subject>` is the name it wrote:

- when the policy defines no subject: `not in subjects: define "<subject>" under subjects`
- when it defines one: `not in subjects: write "<name>", or define "<subject>" under subjects`
- when it defines more: `not in subjects: write one of <names>, or define "<subject>" under subjects`, with `, ` between all but the last two names and ` or ` between those

The problem MUST name every subject the policy defines, sorted by code point as [written_wrong.row](#written-wrong) sorts, each in double quotes, escaped as [message.print](semantics.md#messages) escapes text and never cut, so the right one is there however far it is from what was written.

## Printing the sentence

**[sentence.print.canonical]** The report's `expression` SHOULD be the sentence printed from its parse in one spelling, so that parsing it reads the same check. The spelling has:

- single spaces, and values separated by `, `
- `is` and `is not` before a value, and `equals` and `does not equal` before a field
- `is one of` before written values, and `is in` before a path
- no other spelling of a phrase, like `is equal to`
- a string in single quotes when it holds a backslash but no single quote, no two backslashes in a row, no backslash at the end and no control character, and in double quotes with JSON escapes otherwise
- a dot in front of a field only where [sentence.path.argument](#paths) needs one or where an alias has the same name, and where the name of another subject of the policy starts a `from` line written with a dot, like `.artifact.p`, which without the dot would start a child subject of `artifact`
- numbers in their plain form

Follows from:

- [sentence.print.numbers](#printing-the-sentence): the plain form of a number.
- [sentence.phrase.aliases](#phrases): `is equal to` prints as `is` or `equals`.

Known gaps: [OPEN.md](OPEN.md#where-ergorego-and-the-rust-engine-differ)

**[sentence.print.order]** The `expression` SHOULD print the conditions of a `whose` and the assertions joined with `and` in the order they were written, never sorted, so the same policy prints the same each time it runs, and two policies that differ only in that order print differently.

Follows from:

- [all_of.inputs](semantics.md#all_of), [any_of.inputs](semantics.md#any_of): a row's `inputs` are sorted by name, because they are values that were read, not a sentence.

**[sentence.print.same]** A sentence written in the spelling [sentence.print.canonical](#printing-the-sentence) gives SHOULD print back byte for byte as written. Every line in the corpus is written in that spelling.

**[sentence.print.numbers]** A number in the `expression` SHOULD print as its exact value in decimal, with every digit, no exponent, no zero at the end of a fraction and no `.` when it's whole, and with a `-` only for a value below zero.

**[sentence.print.written_wrong]** A check that isn't a string or an object, or whose `assert`, `any_of`, `for` line or sentences are written wrong, SHOULD still have an `expression`, printed from what was written. Each sentence and the `for` line SHOULD be printed as written, without the whitespace at either end, in the shape of a check written right: `for <line>: ` in front, lines joined with ` and `, and an `any_of` with its options. A `description` or `meta` written wrong SHOULD NOT change it. What can't be printed that way SHOULD be written in angle brackets:

- a check that's neither a string nor an object: `<invalid check>`
- an object with neither `assert` nor `any_of`: `<missing assert>`, without its `for` line
- a line of `assert` that isn't a string: `<invalid assert>`, in the line's place
- an `any_of` that isn't an object: `<invalid any_of>`, and an empty one: `one of: <empty options>`
- an option that's an empty list: `<name>(<empty option>)`, and one that isn't a string or a list of strings: `<name>(<invalid option>)`

A `for` that isn't a string, or that sits next to `any_of`, SHOULD be left out, and an empty `assert` list SHOULD print as empty text.

Follows from:

- [written_wrong](semantics.md#the-model-of-a-check): what is written wrong.
- [sentence.ends](#the-grammar): the whitespace at either end of a sentence and a `for` line.
- [sentence.any_of.expression](#the-shape-of-a-sentence): how an `any_of` prints.

Known gaps: [OPEN.md](OPEN.md#where-ergorego-and-the-rust-engine-differ), how a check prints when its sentences read but it has a field it doesn't take or a `for` that isn't a string

## Naming a path

A row's `inputs`, a ref's entry in `$refs`, an input of an entry in `failures` and a path in an `expression` name the paths they read the way a sentence writes them (see [Paths](#paths)). A name made of keys, positions and `named by` one key, starting at the subject, `$params` or `$input`, can be pasted into a sentence. The `[]` of a list's items has no sentence spelling yet, so a name with it can't. The names `$well_formed` gives the policy's own fields, like `checks.c` or `subjects.deployment.from`, follow [written_wrong.row](#written-wrong) instead.

**[name.keys]** A name MUST write its keys as [sentence.path.string](#paths) writes a path's keys, joined with `.`, so a key with a `$` in it is in double quotes, like `"$schema".x` or `x."$b"`. A first key that is a word of the grammar, or a field named like the subject, MUST have a `.` in front, like `.empty` or `.region`. The subject itself MUST be named by its name, and a name that starts at it follows the rules of this section as a field's name does, so with subject `region`, `first of region` is `item 1 of region`. A name that starts at the input or the params MUST start with `$input` or `$params`, and one that starts at an alias MUST keep the alias, like `pr.author`. The rules of this section MUST hold in a row's `inputs` and in `$refs`, and SHOULD in an input of an entry under `failures` and in an `expression`.

Follows from:

- [sentence.path.string](#paths): which keys are written bare and which in double quotes.
- [sentence.words](#words-a-field-cant-be-called), [sentence.path.subject](#paths): the words of the grammar, the subject's name, and the dot in front of a field named like either.
- [value.refs](semantics.md#values): an entry of `$refs` names its ref as this section names a path.

<!-- examples: name.keys -->

**Examples**

| Check                                                     | Input                                                                                          | Result                                                 |
|-----------------------------------------------------------|------------------------------------------------------------------------------------------------|--------------------------------------------------------|
| `sum of "$c" of tests whose kind is "unit" is at most 15` | `{"builds": [{"id": "b1", "tests": [{"$c": 14, "kind": "unit"}, {"$c": 6, "kind": "unit"}]}]}` | value, sum of "$c" of tests whose kind is "unit" is 20 |
| `metadata."app.kubernetes.io/name" is "web"`              | `{"things": [{"id": "t1", "metadata": {"app": "web"}}]}`                                       | absent, metadata."app.kubernetes.io/name" is missing   |
| `"$schema" is "v1"`                                       | `{"things": [{"id": "t1"}]}`                                                                   | absent, "$schema" is missing                           |

<!-- end examples -->

**[name.dot]** Where a check, a `for` line or the `whose` of a `from` line reads the item's own field, and the field is named like the subject, a parent subject, a part of the subject or an alias of a `for` line, the name MUST have a `.` in front, like `.s`, `.art.k` or `.cov.pct`, so it isn't taken for what `s`, `art.k` or `cov.pct` read. That holds whether the line wrote the `.` or, on the left of a `whose`, left it out. A position goes after the dot, like `item 1 of .art.xs` for `.art.xs[0]`, and the list that a `count of` or a `sum of` reads, or that a walk names with `[]`, keeps the dot, like `.art.xs[]`. The read of the subject, the parent, the part or the alias itself, and a field none of them is named like, MUST have no dot. A name that the subject declares as a part counts even when the part is refused, like `cov` in a child subject whose parent has a part `cov`, or a part whose value isn't a path, but a part of the parent alone doesn't, so in a child with no part of its own `.cov` is named `cov`. This MUST hold in a row's `inputs`, and SHOULD in its message and everywhere under its `failures`. The `from` the report gives for the subject SHOULD keep only a written `.`.

Follows from:

- [sentence.path.start](#paths), [sentence.resolve.clause](#where-a-name-resolves): a key written with a dot reads a field, and the left of a `whose` reads the item's field anyway.
- [report.subjects.from](semantics.md#statuses): the `from` the report gives for a subject.
- [sentence.print.written_wrong](#printing-the-sentence): a check whose `for` isn't a string prints its sentences as written, with their dots.

Known gaps: [OPEN.md](OPEN.md#where-ergorego-and-the-rust-engine-differ)

**[name.index]** A position at the end of a name MUST be written `item <n> of <path>`, counting from 1, so the second item of `xs` is `item 2 of xs`, and so is a position in a list check's `failures` whose path is empty, like `item 2 of xss[]`. A position with more steps after it, or with nothing before it, MUST be written in brackets, counting from 0, like `xs[1].k`. For a subject that is a list, the path before the position is `it`, so an item of it is `item 1 of it`. This MUST hold in a row's `inputs` and in `$refs`, and SHOULD in an input of an entry under `failures` and in an `expression`.

Follows from:

- [sentence.path.index](#paths), [sentence.path.brackets](#paths): the word form of a position counts from 1, and brackets count from 0.

<!-- examples: name.index -->

**Examples**

| Check                | Input                                     | Result                          |
|----------------------|-------------------------------------------|---------------------------------|
| `item 2 of x exists` | `{"things": [{"id": "t1", "x": ["a"]}]}`  | value, item 2 of x is missing   |
| `first of xs is "a"` | `{"things": [{"id": "t1", "xs": []}]}`    | absent, item 1 of xs is missing |
| `xs[1] is "b"`       | `{"things": [{"id": "t1", "xs": ["a"]}]}` | absent, item 2 of xs is missing |

<!-- end examples -->

**[name.ref_step]** A ref step that ends a name MUST be written ` named by ` and its key, like `obj named by $params.a.b`, and no step follows it. A ref step that starts the name, which only [sentence.path.field](#paths) writes, MUST be written `field named by` and its key, like `field named by $params.a.b`, and one that another step follows MUST be written in brackets, like `k[$params.a.b]`. This MUST hold in a row's `inputs` and in `$refs`, and SHOULD in an input of an entry under `failures` and in an `expression`.

Follows from:

- [sentence.path.dynamic](#paths), [sentence.path.brackets](#paths): `named by` and brackets read the key a ref holds.

Known gaps: [OPEN.md](OPEN.md#where-both-engines-differ-from-a-rule)

<!-- examples: name.ref_step -->

**Examples**

| Check                         | Input                                                                 | Result                                                   |
|-------------------------------|-----------------------------------------------------------------------|----------------------------------------------------------|
| `obj named by $params.k is 1` | `{"things": [{"id": "t1", "obj": {"b": 2}}]}`<br>params: `{"k": "b"}` | value, obj named by $params.k is 2, and $params.k is "b" |
| `obj named by $params.k is 1` | `{"things": [{"id": "t1", "obj": {"c": 1}}]}`<br>params: `{"k": "b"}` | absent, obj named by $params.k is missing                |

<!-- end examples -->

**[name.part]** A name that starts with a part's alias MUST start with the alias, and MUST NOT name the steps the alias stands for, so the path `compliance_status.attestations_statuses.coverage-verification.attestation_data.hunks_total` written with the alias is named `coverage.attestation_data.hunks_total`. So MUST a name read through a child subject's parent, like `artifact.pr_attestation.approvers`, and a list the alias stands for is `coverage[]` when it's walked. A path written in full MUST be named in full, whether or not a part stands for it. A position is never hidden: when a walk (`every`, `some`, `count of`, `sum of` or a `for` line) goes through a list inside a part's path, not at its end, every name from that walk MUST use the full path, like `pull_requests[2].reviews[0].state` for a part `reviews` that stands for `pull_requests.reviews`. Only the names differ, and the values read are the same. This MUST hold in a row's `inputs`, and SHOULD in the `expression` of its check and in the names under its `failures`.

Known gaps: [OPEN.md](OPEN.md#where-ergorego-and-the-rust-engine-differ)

## Expressions

Each check's definition in the report has an `expression` that says what it checks.

## Checks Ergo adds

**[added.text]** The checks Ergo adds SHOULD have these descriptions and expressions, where `<type>` is the name of the requirement's subject, `<n>` its `min_subjects`, and `<from>` the name of the subject's `from`, or `$input` when it has no steps:

- `$well_formed`: `The requirement is written correctly` and `count(problems) == 0`.
- `$min_subjects`: `The in-scope <type> count is at least <n>` and `count(matching(<from>)) >= <n>`, or with `min_subjects: 0`, `The <type> list can be read` and `<from> can be read`.
- `$unique_ids`: `Every <type> has a unique id` and `count(missing(ids(<from>))) + count(repeated(ids(<from>))) == 0`.
- `$applies`: `The <type> is in scope`, and the `from` line's filters in the order written, joined with ` and `.

When `from` starts at the input with a `named by` step, `<from>` is as written, whatever steps follow, like `every $input named by $params.k.x`, and `item 1 of $input named by $params.k` for `first of $input named by $params.k`. For a subject that goes on into another subject, `<from>` is its `from` as written, starting with that subject's name, like `artifact.pull_requests`, or `artifact.pr_attestation.pull_requests` from a part of it.

Follows from:

- [unique_ids.ancestors.entry](semantics.md#requirements): the description and the expression of `$unique_ancestor_ids`.
- [name.keys](#naming-a-path), [name.index](#naming-a-path): how `<from>` names a path, so one that starts with a position on the input starts at `$input`, like `item 1 of $input` for `$input[0]` or `every $input[1].commits`.
- [report.requirements](semantics.md#statuses): each check Ergo adds has an entry in its requirement's `checks`.

**[added.inputs]** The input of `$min_subjects` MUST be named `in-scope <type> count`, the input of `$unique_ids` `repeated <type> ids`, and the input of each `$unique_ancestor_ids` row `repeated <ancestor> ids`, where `<ancestor>` is the subject's parent or grandparent that the row is about, outermost first. In the `$well_formed` row, a `require` written wrong MUST have `neither every nor some`, a `checks` that is empty `empty: write at least one check, a name and then a sentence`, and a requirement without a `subject` `missing: write the name of a subject`, followed by `, like` and the policy's first subject by name, in double quotes, when the policy defines one.

Follows from:

- [well_formed](semantics.md#requirements): the first two inputs of `$well_formed` are `count(checks)` and `require`.
- [unique_ids.ancestors](semantics.md#requirements): which ancestors a requirement checks.
- [policy.old_fields](#policies): a field Ergo doesn't know has `unknown field`.
- [written_wrong.subject](#written-wrong): the problem of a `subject` that isn't in `subjects`.

**[added.causes]** Each entry of a requirement's `causes` MUST be an object with two fields: `cause`, the cause, and `rows`, the number of rows that have it.

Follows from:

- [report.causes](semantics.md#statuses): which causes are listed, in which order, and which rows count.

## Examples

Experimental. A policy can carry examples: inputs, each with the outcome its report must have. Each engine's own tool runs them, like `ergo test` in the [CLI](../CLI.md), which also shows outcomes written in YAML. What an outcome means, what each change of a `when` line makes and how the outcome is checked on it, is in [semantics.md](semantics.md#examples).

Apart from [examples.ignored](#examples), the rules here are runner rules ([README.md](README.md#two-kinds-of-rules)): a tool that runs examples follows them, and an engine that only builds reports doesn't need them.

**[examples.shape]** Everything for testing sits under one top-level field, `tests`, an object. It MUST have no field but these:

- `examples`, a list of examples.
- `params`, the params every example runs with.
- `inputs`, an object that maps a name to an input, so each name is unique and their order doesn't count.
- `values`, an object that maps a name to any value, for a `when` line to name ([when.value](#examples)).

Each example is an object, and MUST have no field but these:

- `name`, any non-empty text, unique among the examples.
- `description`, optional, text for people.
- `meta`, optional, an object or `null`, that Ergo never reads.
- `input`, and optional `params`, as [examples.input](#examples) says.
- `outcome`, as [outcome.lines](#examples) says.
- `when`, optional, a line or a list of lines ([when.line](#examples)), and `for`, an optional line next to it ([when.for](#examples)).

**[examples.input]** An `input` written as text is the name of an input in `tests.inputs`, and the example MUST run on that input whole, with nothing merged into it. Any other `input`, an object, a list, a number, a boolean or `null`, is the input itself. So an input that is text needs a name under `tests.inputs`. An example's own `params`, any value, MUST replace `tests.params` completely, with no merge, and with neither the example runs with `{}`.

**[examples.refused]** A runner MUST refuse a policy where:

- `tests` isn't an object, or has a field other than `examples`, `params`, `inputs` and `values`, so a mistyped name isn't skipped without a word.
- `tests.examples` isn't a list or is empty, or `tests.inputs` or `tests.values` isn't an object.
- a name in `tests.values` can't be written in a `when` line ([when.value](#examples)).
- a top-level `examples` or `example_params` is written, what `tests.examples` and `tests.params` were called before.
- an example isn't an object, has no `name`, no `input` or no `outcome`, has a `description` that isn't text, a `meta` that is neither an object nor `null`, any other field, or the same `name` as another.
- an example's `input` is text that names no input in `tests.inputs`. The message SHOULD be `no input named <name> in tests.inputs`.
- an example's `outcome` isn't written as [outcome.lines](#examples) says: not a list, an empty list, an item that is neither a line nor a heading with a list of lines, a heading without a status and with no lines, or a heading that could name two requirements.

Follows from:

- [policy.unknown_fields](#policies): the report lists a top-level `examples` or `example_params` as unknown fields.

**[examples.ignored]** A report MUST ignore `tests`, whether it is written correctly or not, so a mistake in an example never fails a policy. With or without `tests`, everything the verdicts class of [Conformance](semantics.md#conformance) compares MUST be the same, `$well_formed` included, and the rest of the report SHOULD be the same. Only a runner of the examples reads it.

**[when.line]** An example's `when` MUST be a line, as text, or a non-empty list of lines, and each line MUST hold one change to the example's input, in one of the forms `<path> becomes <value>`, `<path> goes missing`, `<path> gets <value>`, `<path> goes in reverse order` and `<path> appears as <value>`. A line changes the input, and isn't a condition on running the example. `goes in reverse order` puts the items of a list in another order, and `appears as` adds a field that isn't there, so it is the opposite of `goes missing`, and `becomes` stays for a field that is there. Only `becomes` and `goes missing` can start with `every` or `one of`. An example with several changes lists one line for each.

Follows from:

- [sentence.path.argument](#paths): each form starts with a path, as a sentence does.
- [when.line.path](#examples): `gets`, `goes in reverse order` and `appears as` take neither `every` nor `one of`.
- [when.variations](semantics.md#examples): the lines of an example change its input together.
- [when.reading.refused](#examples): a runner refuses a `when` that isn't text or a non-empty list of text.

**[when.line.path]** `member of` can follow `every` and `one of`, as it follows `every` in a check. `gets`, `goes in reverse order` and `appears as` take neither, because [walk.lists](semantics.md#every-and-some) would walk into the list they change, and each makes one change. So a line with them MUST be written wrong ([when.refused_words](#examples)), and lists inside lists go on the `for` line.

A path can start with a position, as [sentence.path.index](#paths) writes it, which picks that one item and takes the place of `every` and `one of`. A line with both is written wrong, and SHOULD say `in a when line, a position takes the place of every and one of`. A number in brackets isn't a position here: it is one more step of the path, so the line reads and changes that one item, and it reads after `every` or `one of` too, with no problem.

`goes missing` and `goes in reverse order` are fixed phrases, so `missing`, `reverse` and `order` never stand where a path or a value is read. `becomes`, `gets`, `goes`, `missing`, `reverse`, `order` and `appears` aren't words of the grammar ([sentence.words](#words-a-field-cant-be-called)), so a field with one of those names needs no dot.

Follows from:

- [sentence.for.pick](#the-for-line): a number in brackets picks nothing there either.

**[when.reading]** A `when` line and an example's `for` line MUST be read with the rules of a check's paths, walks and aliases, and SHOULD give the messages a check gives for the same rule. Their paths start at the input, so a bare name is a field of the input, as in a `from` line. In every `when` line of the example, a bare name that is an alias of the example's `for` line is the alias, and the same name after a dot is the input's field. With no `for` line there is no alias. A path that starts with `field named by <key>` MUST read the input's field the key names, as `$input named by <key>` does, with a key from `$params`, `$input`, the input or an alias of the `for` line.

The path after `every` or `one of`, and the path of a position on the `for` line, MUST take ten steps at most, and SHOULD say `every and one of over more than ten steps aren't supported yet`. A line that is only a path SHOULD say `nothing after the path at column <n>: expected a change, like "becomes", "gets" or "goes missing"`.

Follows from:

- [sentence.path.string](#paths), [sentence.path.start](#paths), [sentence.walk.steps](#every-some-and-whose), [sentence.for.alias](#the-for-line): the rules of a check's paths, walks and aliases, and their messages.

**[when.reading.input]** The path a `when` line changes, and the path of each item of the `for` line, MUST go into the input, because an example's `input` is the whole input, and a different one belongs to another example. These are written wrong:

- A path that starts at `$params`. It SHOULD say `a when line changes the input, never $params`, or on the `for` line `an example's for line reads the input, never $params`.
- `$input` on its own. It SHOULD say `a when line changes a part of the input, not the whole of it`, or on the `for` line `an example's for line takes a list inside the input, not the whole of it`.

A position on `$input` on the `for` line is read as a `from` line reads it ([subjects.from](semantics.md#requirements)), so it isn't refused. A value can still read `$params` or `$input`.

**[when.reading.refused]** A runner MUST refuse an example whose `for` line isn't text, whose `when` is neither text nor a non-empty list of text, or with a line that doesn't read or is written wrong. It MUST NOT run the example without the line. The message SHOULD name a line by its number when `when` is a list, in `when line <n>: <problem>`, and say `when lists no lines` or `when line <n> isn't text` when `when` isn't written as a list of text.

**[when.value]** The value after `becomes`, `gets` or `appears as` MUST be read as the right side of a check is ([sentence.path.argument](#paths)), with no exception: a quoted string is text, `null`, `true`, `false` and a number are values, and a bare name, a name written with a dot, `$params` or `$input` is a path. A `plus`, a `count of`, a `sum of`, an elapsed time, `followed by` and a list of values don't read there.

Any other value, like an object or a list, is named in `tests.values` and written `the value <name>`. The value MUST be used as it is written there, `null` included, and is never read as a path. The name is written as an alias is, a bare word that isn't `params`, `input` or a word of the grammar, or the line is written wrong, and SHOULD say `<name> can't name a value`. A runner MUST refuse a name that isn't in `tests.values`, saying `no value named <name> in tests.values`, and a name in `tests.values` that can't be written that way, saying `tests.values: "<name>" can't name a value: a name is a bare word, not params, input or a word of the grammar`. A value no line names is fine. `the` and `value` aren't words of the grammar, so a line can read a field named `the`.

Follows from:

- [sentence.for.alias](#the-for-line): how an alias is written.
- [examples.shape](#examples): `tests.values`.

**[when.for]** An example can have a `for` line next to its `when` line. It holds one or two items separated by `, `. Each item is `every` or `one of`, an optional `member of`, a path and `as` an alias, or a position, as [sentence.for.pick](#the-for-line) writes it, a path and `as` an alias. A second item can start at the first item's alias. These are written wrong, and SHOULD say:

- `every` or `one of` with a position: `in an example's for line, a position takes the place of every and one of`.
- a third item: `a for line holds two items at most`.
- an item that starts with anything else: `an item starts with "every", "one of" or a position, like "last of"`.
- an item without an alias: `an item ends with "as" and a name, like "every deployments as d"`.

A runner MUST refuse an example with a `for` line and no `when` line, and one whose `for` line gives an alias that neither a later item nor any `when` line reads, saying `nothing reads the alias <alias>`, because a word is never ignored ([when.refused_words](#examples)). An alias follows [sentence.for.alias](#the-for-line), and SHOULD say `params can't be an alias` and `<alias> is given twice`.

**[when.refused_words]** A word that a check takes but that means nothing for a change MUST be refused, and never ignored or read as another word. Every word a line refuses SHOULD be named, in the order written, with these messages, where `<line>` is `a when line` or `an example's for line`:

- `some`: `in <line>, write one of instead of some`.
- `whose` or `that`: `<line> takes no <word>: to change only some items, write another input`.
- `distinct` or `sorted by`: `<line> takes no <word>`.
- `, if any,`: `<line> takes no if any`.

In a `when` line, `every` or `one of` before `gets`, `goes in reverse order` or `appears as` ([when.line.path](#examples)) SHOULD say `<change> takes no every or one of: to <what> inside lists, put them on the for line`, where `<what>` is `add to lists`, `reverse lists` or `add a field to objects`.

`some` means at least one in a check, and a change takes one item at a time, which `one of` says. The input is written above the example, so one that needs other items uses another input, and items that are the same are told apart by their position, so `whose`, `that` and `distinct` aren't needed. Order belongs to the policy, so `sorted by` isn't either.

**[outcome.lines]** An outcome MUST be a non-empty list. Each item MUST be a string or an object with one key:

- `compliant` or `not compliant`.
- a requirement line, `<requirement> is met`, `<requirement> is not met` or `<requirement> is not applicable`, with the requirement's name as the policy writes it.
- an object whose key is a heading and whose value is the list of check lines under it. The heading is a requirement line, or a requirement's name on its own. A heading with a status can have `null` or an empty list, and a heading without one needs at least one line.

A heading that is the name of one requirement and also another requirement's name with a status MUST be refused. So with requirements `<name>` and `<name> is met`, the heading `<name> is met` is refused, `<name> is met is met` is the status of the second, and the line `<name> is met` with the heading `<name>` gives the status of the first with its lines.

Follows from:

- [examples.refused](#examples): a runner refuses a policy whose outcome isn't written as this rule says.

**[outcome.lines.check]** A check line MUST be `<subject> <id> passes <check>` or `<subject> <id> fails <check>`, optionally followed by ` with cause <cause>` and then by ` because <message>`:

- `<subject>` is the subject's name as the policy writes it, spaces included and without quotes.
- `<check>` is the name of a check of the heading's requirement.
- `<cause>` is a cause a failed row can have, `not_an_object`, `ambiguous`, `unusable`, `absent`, `null` or `value`.
- `<message>` runs to the end of the line.

A child subject's id MUST be followed by ` in <parent> <id>` for its parent, and one more ` in <subject> <id>` for each subject above it, outermost last, every time, even when the id is unique, as its row's `in` names them. The order is the one the `from` lines give, and a subject that narrows another takes that subject's parents.

A line with ` with cause ` or ` because ` after `passes <check>` can't be read, as a `passes` line ends at its check, and nor can a word after ` with cause ` that isn't a cause: its example MUST fail. When more than one check name fits, the line names the longest check that the rest of the line is, or that ` with cause ` or ` because ` follows.

Follows from:

- [Causes](semantics.md#causes): the causes a failed row can have.
- [outcome.ids](#examples): how an id is written.

**[outcome.lines.unread]** A check line whose rest, after `passes` or `fails`, starts with a check name and a space, and can't be read, and that [outcome.lines.check](#examples) doesn't already refuse with its own message (` with cause ` after `passes`, or no cause after ` with cause `), SHOULD say `after <check>, expected "with cause" or "because", found "<word>"`, or `expected the end of the line` after `passes`, naming the longest such check, and `it has nothing after because` when `because` ends a `fails` line.

**[outcome.lines.scope]** A subject's `$applies` row MUST have a scope line instead of a check line: `<subject> <id> is in scope`, `<subject> <id> is out of scope`, or `<subject> <id> is out of scope because <message>`, with ` in <subject> <id>` for each parent after the id, as for a check line. `passes $applies` and `fails $applies` can't be read, and their example MUST fail.

Follows from:

- [outcome.lines.check](#examples): the subjects and ids after ` in `.

**[outcome.lines.added]** A line for one of the checks Ergo adds whose rows have no id, `$min_subjects`, `$unique_ids`, `$unique_ancestor_ids` and `$well_formed`, MUST be a check line with that name as `<check>` and no id. When its row is for the heading's requirement's own subject and has no `in`, the line has no subject either, and starts with `passes` or `fails`. Otherwise it names the row's subject and each subject of its `in`, as a child subject's line does. These can't be read, and their example MUST fail: a line with an id and one of these names, a line that names the requirement's own subject with no `in`, and a line whose subjects after `in` are neither all the ones the subject is read inside nor none.

Follows from:

- [outcome.lines.check](#examples): how a child subject's line names its subjects after ` in `.

**[outcome.ids]** An id in a check line MUST be written as a JSON value, and a plain word needs no quotes. A word that reads as a JSON number, `true`, `false` or `null` is that value, and any other word is a string. A string goes in double quotes, as JSON writes it, when it would read as one of those values, when it's empty, starts with a double quote or holds whitespace of any kind, like a space, a tab, a line break or U+2028, or a control character.

An id that is an object or a list can't be written yet, apart from the id of a subject identified by its position, its own or the one of the subject it narrows:

- A position of two or more parts is written as the parts joined by `.`, a number as it is and a key as a path writes a key.
- A one-part id that holds a `.` goes in quotes.
- For such a subject, after its name or after ` in `, a runner reads a word with a `.` outside quotes as a list of parts, and any other word as above.
- Each part of such a list is a number when it reads as a JSON number and a key otherwise, quoted or not. So a part that reads as `true`, `false` or `null` is a key, where a one-part id would be that value.

Follows from:

- [ids.printed](semantics.md#ids): the id of a subject identified by its position.
- [name.keys](#naming-a-path): how a path writes a key.

**[outcome.ids.reading]** A runner MUST read the subject's name first, trying the policy's subject names longest first, every name in its `subjects` whether a requirement uses it or not. After the id, each ` in ` is followed by a subject's name, read the same way, longest first, and an id. The runner MUST NOT try a shorter name when the line then fails to read, so an id that starts with the rest of a longer name is written in quotes.

These lines can't be read, and their example MUST fail: a line whose subjects after `in` aren't the ones its row's `in` names, in that order, a line with no `in` for a child subject, apart from a line for a check Ergo adds whose row has no `in`, and a line with an `in` for a subject read from the input.
