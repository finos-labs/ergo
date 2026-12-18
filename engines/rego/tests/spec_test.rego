package spec_test

import data.ergo

known_differences := {
	"any_of / any_of with a ref to a param of the wrong type / fails the row as unusable even when another option passes",
	"derived / a count over a list reached through a list, whose whose compares the item's value with a root read through a key the item holds, puts in each item entry the field the whose read inside the item / the root is missing and the items have the key but their own value is missing or null",
	"derived / a count over a list reached through a list, whose whose compares the item's value with a root read through a key the item holds, puts in each item entry the field the whose read inside the item / the root is null and the items have the key but their own value is missing or null",
	"derived / a count over a list reached through a list, whose whose compares the item's value with a root read through a key the item holds, puts in each item entry the field the whose read inside the item / the root isn't an object and the items have the key but their own value is missing or null",
	"derived / a count whose whose has a condition that leaves an item out and one that can't decide it / fails as absent when the item the name leaves out has no conclusion, whatever order the conditions are in, and some passes",
	"derived / a count whose whose has a condition that leaves an item out and one that can't decide it / fails as null when the item the name leaves out has a null conclusion, whatever order the conditions are in, and some passes",
	"derived / a parent's name used as the named by key of a count's whose, with no for line, is read before any item, so it fails on an empty list too / fails as unusable on a parent that isn't text, before any item, whether es is empty, null or missing",
	"derived / a plus in the that of a sum is the right side of the condition / adds only the values that are $params.m plus $params.k, and passes when they add up to 2",
	"derived / a plus in the whose of a count is the right side of the condition / reads m plus k on each item, adds nothing to the count, and passes when one item's n is its m plus its k",
	"derived / a sum of a params list in the whose of a count is read / reads the sum of $params.l once, counts the items whose n is that sum, and passes when one is",
	"field_named_by / a field called field is written with a dot, and then named by reads a key of it / fails as value when that key holds another value, and the name keeps the dot",
	"field_named_by / a field called field is written with a dot, and then named by reads a key of it / reads the key f holds inside the subject's field called field",
	"field_named_by / a field named by a bare key reads the subject's field the key names / fails as value when the field that which names holds another value",
	"field_named_by / a field named by a bare key reads the subject's field the key names / passes when the subject's which names a field that holds the value",
	"field_named_by / a field named by a key of the input reads the subject's field the key names / fails as value when the field that $input.which names holds another value",
	"field_named_by / a field named by a key of the input reads the subject's field the key names / passes when $input.which names a field that holds the value",
	"field_named_by / a field named by a param at the top of a check reads the subject's field the param holds, and passes when it is the value / reads the subject with a field called field in it, which stays unread",
	"field_named_by / a field named by a param passes when the field the param holds is the value, whatever the others hold / reads the subject with a field called field in it, which stays unread",
	"field_named_by / a field named by a param reads another field when the param holds another name, and fails as value when that field differs / reads the subject with a field called field in it, which stays unread",
	"field_named_by / a field named by a param that holds a path with a dot names one key, so a nested field isn't found and it fails as absent / reads the subject with a field called field in it, which stays unread",
	"field_named_by / a field named by a param that is missing fails as absent and names the param / reads the subject with a field called field in it, which stays unread",
	"field_named_by / a field named by a param that is null fails as null and names the param / reads the subject with a field called field in it, which stays unread",
	"field_named_by / a field named by a param that isn't text fails as unusable and names the param / reads the subject with a field called field in it, which stays unread",
	"field_named_by / a field named by a param that names a field the subject doesn't have fails as absent / reads the subject with a field called field in it, which stays unread",
	"field_named_by / a field named by a param whose field is null fails as null / reads the subject with a field called field in it, which stays unread",
	"field_named_by / a field named by on the left of a whose reads its key from the params before any item, so a key that is a number fails every check that reads it, on an empty list too / fails every check, says the param first and then the empty list (mirrors walks / an every, a some or a for item that reads a named by key from $input reads the key before any item, on an empty list too / the key is a number; rules sentence.path.dynamic and for.roots.phrases)",
	"field_named_by / a field named by on the left of a whose reads its key from the params before any item, so a key that is missing fails every check that reads it, on an empty list too / fails every check, says the param first and then the empty list (mirrors walks / an every, a some or a for item that reads a named by key from $input reads the key before any item, on an empty list too / the key is missing; rules sentence.path.dynamic and for.roots.phrases)",
	"field_named_by / a field named by on the left of a whose reads its key from the params before any item, so a key that is null fails every check that reads it, on an empty list too / fails every check, says the param first and then the empty list (mirrors walks / an every, a some or a for item that reads a named by key from $input reads the key before any item, on an empty list too / the key is null; rules sentence.path.dynamic and for.roots.phrases)",
	"field_named_by / a for line reads the subject's list the param names / passes when every item is ok",
	"field_named_by / a key from the params that is a number fails the count with its cause, before any item, on an empty list too / fails as unusable and names the param",
	"field_named_by / a key from the params that is missing fails a count with the field on its right, before any item, on an empty list too / fails as absent and names the param",
	"field_named_by / a key from the params that is missing fails the count with its cause, before any item, on an empty list too / fails as absent and names the param",
	"field_named_by / a key from the params that is null fails a count with the field on its right, before any item, on an empty list too / fails as null and names the param",
	"field_named_by / a key from the params that is null fails the count with its cause, before any item, on an empty list too / fails as null and names the param",
	"field_named_by / a key that is an alias of the for line, after field named by on the left of a whose, like a bare key after named by / fails the item of xs as unusable when the key x isn't text and as null when it's null, with es empty, and passes when it's text (mirrors for / a named by key that is an alias of the for line, in the whose of its second list, is read before any item of that list, so it fails on an empty list too; rules sentence.path.dynamic and for.named_by)",
	"field_named_by / a key that is an alias of the for line, after field named by on the right of a whose, like a bare key after named by / fails the item of xs as unusable when the key x isn't text and as null when it's null, with es empty, and passes when it's text (mirrors for / a named by key that is an alias of the for line, in the whose of its second list, is read before any item of that list, so it fails on an empty list too; rules sentence.path.dynamic and for.named_by)",
	"field_named_by / a key that is the whole subject or a part is written wrong after field named by, as after any named by / is written wrong with the problem of the key",
	"field_named_by / a lookup in the params with a key on the left of a whose is written wrong, whatever the key is / is written wrong and says to put the name on the right",
	"field_named_by / a name from the params on the left of the whose of a for line is written wrong, and says so after for: / is written wrong and says to put the name on the right",
	"field_named_by / a name from the params on the left of the whose of a from line is written wrong / is written wrong and says to put the name on the right",
	"field_named_by / a name from the params or the input on the left of a whose is written wrong, in a count, an every and a some / is written wrong and says to put the name on the right",
	"field_named_by / a quoted key after named by is written wrong, on a field and on a path alike / is written wrong and says to write the key as a quoted name in the path",
	"field_named_by / an item without the field the param names can't be decided, so the count fails as absent and says the item / fails as absent and names the second item",
	"field_named_by / count of a list that field named by reads, like count of a bare list / counts an empty list as 0, so it fails as value here (mirrors derived / count of a list / counts an empty list as 0, so it fails as value here; rules sentence.path.dynamic and tally.count)",
	"field_named_by / count of a list that field named by reads, like count of a bare list / fails as absent when the list is missing, with the count shown as null (mirrors derived / count of a list / fails as absent when the list is missing, with the count shown as null; rules sentence.path.dynamic and tally.count)",
	"field_named_by / count of a list that field named by reads, like count of a bare list / fails as null when the list is null (mirrors derived / count of a list / fails as null when the list is null; rules sentence.path.dynamic and tally.count)",
	"field_named_by / count of a list that field named by reads, like count of a bare list / fails as unusable when the list is a string (mirrors derived / count of a list / fails as unusable when the list is a string; rules sentence.path.dynamic and tally.count)",
	"field_named_by / count of a list that field named by reads, like count of a bare list / fails as unusable when the list is an object (mirrors derived / count of a list / fails as unusable when the list is an object; rules sentence.path.dynamic and tally.count)",
	"field_named_by / count of a list that field named by reads, like count of a bare list / fails as value when the count is different (mirrors derived / count of a list / fails as value when the count is different; rules sentence.path.dynamic and tally.count)",
	"field_named_by / count of a list that field named by reads, like count of a bare list / passes when the list has that many items, and shows the number and the items (mirrors derived / count of a list / passes when the list has that many items, and shows the number and the items; rules sentence.path.dynamic and tally.count)",
	"field_named_by / count of reads the subject's list the param names / passes when the list holds two items",
	"field_named_by / count of reads the subject's list the param names, and fails as value when the count differs / fails as value when the list holds one item",
	"field_named_by / every over a list that field named by reads, like every over a bare list / fails as absent when the list is missing, and lists the list (mirrors walks / every over one list of objects / fails as absent when the list is missing, and lists the list; rules sentence.path.dynamic and walk.lists)",
	"field_named_by / every over a list that field named by reads, like every over a bare list / fails as null when the list is null, and lists the list (mirrors walks / every over one list of objects / fails as null when the list is null, and lists the list; rules sentence.path.dynamic and walk.lists)",
	"field_named_by / every over a list that field named by reads, like every over a bare list / fails as unusable when the list is a string, with nothing walked (mirrors walks / every over one list of objects / fails as unusable when the list is a string, with nothing walked; rules sentence.path.dynamic and walk.lists)",
	"field_named_by / every over a list that field named by reads, like every over a bare list / fails as value on an empty list, and lists the list (mirrors walks / every over one list of objects / fails as value on an empty list, and lists the list; rules sentence.path.dynamic and walk.lists)",
	"field_named_by / every reads the subject's list the param names / passes when every item is 1",
	"field_named_by / every with if any over a list that field named by reads passes on an empty list, like every with if any over a bare list / passes when the list is empty (mirrors walks / every with if any / passes when the outer list is empty; rules sentence.path.dynamic and sentence.every.if_any)",
	"field_named_by / every with if any over a list that field named by reads still fails when the list is missing, null or text, like every with if any over a bare list / fails as absent when the list is missing, and lists the list (mirrors walks / every over one list of objects / fails as absent when the list is missing, and lists the list; rules sentence.path.dynamic and sentence.every.if_any)",
	"field_named_by / every with if any over a list that field named by reads still fails when the list is missing, null or text, like every with if any over a bare list / fails as null when the list is null, and lists the list (mirrors walks / every over one list of objects / fails as null when the list is null, and lists the list; rules sentence.path.dynamic and sentence.every.if_any)",
	"field_named_by / every with if any over a list that field named by reads still fails when the list is missing, null or text, like every with if any over a bare list / fails as unusable when the list is a string, with nothing walked (mirrors walks / every over one list of objects / fails as unusable when the list is a string, with nothing walked; rules sentence.path.dynamic and sentence.every.if_any)",
	"field_named_by / for over a list that field named by reads, like for over a bare list / says only the empty list when the sentence passes (mirrors for / a for line whose list fails, with a sentence that reads no alias / says only the empty list when the sentence passes; rules sentence.path.dynamic and for.walk)",
	"field_named_by / for over a list that field named by reads, like for over a bare list / says the sentence first and then the empty list (mirrors for / a for line whose list fails, with a sentence that reads no alias / says the sentence first and then the empty list; rules sentence.path.dynamic and for.walk)",
	"field_named_by / for over a list that field named by reads, like for over a bare list / says the sentence first and then the list that isn't a list (mirrors for / a for line whose list fails, with a sentence that reads no alias / says the sentence first and then the list that isn't a list; rules sentence.path.dynamic and for.walk)",
	"field_named_by / for over a list that field named by reads, like for over a bare list / says the sentence first and then the missing list (mirrors for / a for line whose list fails, with a sentence that reads no alias / says the sentence first and then the missing list; rules sentence.path.dynamic and for.walk)",
	"field_named_by / for over a list that field named by reads, like for over a bare list / says the sentence first and then the null list (mirrors for / a for line whose list fails, with a sentence that reads no alias / says the sentence first and then the null list; rules sentence.path.dynamic and for.walk)",
	"field_named_by / the left of a whose is a field of the item, and field named by reads the one the param names / counts no item when conclusion holds no failure, and passes",
	"field_named_by / the left of a whose is a field of the item, and field named by reads the one the param names / counts one item when conclusion holds a failure, and fails as value",
	"field_named_by / the left of a whose reads another field of the item when the param names another / counts no item, because no status is a failure",
	"field_named_by / the left of a whose with a bare key reads the item's own field as the key / counts the item whose which names a field that holds a failure",
	"field_named_by / the left of a whose with a key of the input reads the key once and the item's field / counts the item whose conclusion is a failure when $input.which is conclusion",
	"field_named_by / the left of a whose with the subject's name as the key reads the subject's field as the key / counts the item whose conclusion is a failure when the subject's which is conclusion",
	"field_named_by / the right of a whose reads the item's field the param names / counts the item whose conclusion equals its status, and passes",
	"field_named_by / the right of a whose reads the item's field the param names / counts the two items whose conclusion equals their status, and fails as value",
	"field_named_by / whose with field named by on a for item, like whose with a bare field / an item that whose keeps and that fails is listed with its position in the whole list (mirrors for / whose on a for item / an item that whose keeps and that fails is listed with its position in the whole list; rules sentence.path.dynamic and for.pass)",
	"field_named_by / whose with field named by on a for item, like whose with a bare field / an item that whose leaves out is not checked, and is not listed (mirrors for / whose on a for item / an item that whose leaves out is not checked, and is not listed; rules sentence.path.dynamic and for.pass)",
	"field_named_by / whose with field named by on a for item, like whose with a bare field / an item whose kind has the wrong type is undecided, but a string that differs is just left out (mirrors for / whose on a for item / an item whose kind has the wrong type is undecided, but a string that differs is just left out; rules sentence.path.dynamic and for.pass)",
	"field_named_by / whose with field named by on a for item, like whose with a bare field / an item whose kind is missing is undecided: every fails as absent, listing it, with no sentence checked (mirrors for / whose on a for item / an item whose kind is missing is undecided: every fails as absent, listing it, with no sentence checked; rules sentence.path.dynamic and for.pass)",
	"field_named_by / whose with field named by on a for item, like whose with a bare field / an item whose kind is null is undecided, and fails as null (mirrors for / whose on a for item / an item whose kind is null is undecided, and fails as null; rules sentence.path.dynamic and for.pass)",
	"field_named_by / whose with field named by on a for item, like whose with a bare field / under some, an undecided item and a failed item give the first cause, absent (mirrors for / whose on a for item / under some, an undecided item and a failed item give the first cause, absent; rules sentence.path.dynamic and for.pass)",
	"field_named_by / whose with field named by on a for item, like whose with a bare field / when whose leaves no item in, every and some fail as value and if any passes (mirrors for / whose on a for item / when whose leaves no item in, every and some fail as value and if any passes; rules sentence.path.dynamic and for.pass)",
	"field_named_by / whose with field named by under every with if any, like whose with a bare field / passes when whose leaves no items (mirrors walks / whose under every with if any / passes when whose leaves no items; rules sentence.path.dynamic and sentence.every.if_any)",
	"field_named_by / whose with field named by under every with if any, like whose with a bare field / still fails as absent when the list is missing (mirrors walks / whose under every with if any / still fails as absent when the list is missing; rules sentence.path.dynamic and sentence.every.if_any)",
	"field_named_by / whose with field named by under every with if any, like whose with a bare field / still fails when a kept item fails (mirrors walks / whose under every with if any / still fails when a kept item fails; rules sentence.path.dynamic and sentence.every.if_any)",
	"field_named_by / whose with field named by under every with if any, like whose with a bare field / still fails when an item cannot be decided (mirrors walks / whose under every with if any / still fails when an item cannot be decided; rules sentence.path.dynamic and sentence.every.if_any)",
	"field_named_by / whose with field named by under every, like whose with a bare field / fails as absent when the list is missing, with nothing walked (mirrors walks / whose under every / fails as absent when the list is missing, with nothing walked; rules sentence.path.dynamic and sentence.whose.every)",
	"field_named_by / whose with field named by under every, like whose with a bare field / fails as null when the field whose reads is null (mirrors walks / whose under every / fails as null when the field whose reads is null; rules sentence.path.dynamic and sentence.whose.every)",
	"field_named_by / whose with field named by under every, like whose with a bare field / fails as value when a kept item fails, and lists only that item (mirrors walks / whose under every / fails as value when a kept item fails, and lists only that item; rules sentence.path.dynamic and sentence.whose.every)",
	"field_named_by / whose with field named by under every, like whose with a bare field / fails as value when the list is empty, and lists the list (mirrors walks / whose under every / fails as value when the list is empty, and lists the list; rules sentence.path.dynamic and sentence.whose.every)",
	"field_named_by / whose with field named by under every, like whose with a bare field / fails as value with no failed items when whose leaves no items (mirrors walks / whose under every / fails as value with no failed items when whose leaves no items; rules sentence.path.dynamic and sentence.whose.every)",
	"field_named_by / whose with field named by under every, like whose with a bare field / fails with the cause of an item that whose cannot decide, listed by the field whose could not read (mirrors walks / whose under every / fails with the cause of an item that whose cannot decide, listed by the field whose could not read; rules sentence.path.dynamic and sentence.whose.every)",
	"field_named_by / whose with field named by under every, like whose with a bare field / passes when the kept items pass, and an item whose leaves out is not checked (mirrors walks / whose under every / passes when the kept items pass, and an item whose leaves out is not checked; rules sentence.path.dynamic and sentence.whose.every)",
	"field_named_by / a key that is an alias of the for line, after field named by on the right of a whose, like a bare key after named by / fails as unusable when the key x.k isn't text, even with es empty, because the key is read before any item",
	"field_named_by / a key that is an alias of the for line, after field named by x.k on the left of a whose, is read before any item, so a number fails even with the list empty / fails as unusable when the key x.k isn't text, even with es empty, because the key is read before any item",
	"field_of / a that between the field and of with a position in words in a key on its right side is written wrong: first of / is written wrong, because the first of in the key is an of on the right side of the that",
	"field_of / a sum of a field in front of a list with a whose, named like a for alias, adds up the alias, which shadows a field with the same name, is 2 / the alias is 5 on each of the two unit tests, so the sum is 10, not the 2 the tests' own d add up to, and the check fails",
	"field_of / a count of a field in front of a list with a whose, named like a for alias, reads the field the alias stands for on each kept item, so a missing one fails it / the alias holds no n, so d.n is missing for each of the two unit tests and the count fails as absent, though the tests' own d are there",
	"field_of / a field read through the item's named by key in front of a list with whose, named like a for alias, is the alias, which shadows a field with the same name / the alias read through the unit test's key is 1, and the unit test's own field isn't, and the row shows the line's list and the walked list only",
	"field_of / a key of a field in front of a list with whose, named like a for alias, is the alias, which shadows the item's own field of the same name / the alias is \"a\" and the unit test's own e is \"b\", so vals read through the alias is 1 and the check passes",
	"field_of / a field with a dot in front of a list with whose and a list along the field, named like a for alias, reads the field and not the alias / the commit of the kept pull request is ok, and the alias holds a sha that is not",
	"field_of / a tally of a field with a dot in front of a list with a whose, named like a for alias, reads the field of each kept item and not the alias / the field of the two unit tests is counted and added up, and the alias holds text",
	"for / a count of or sum of whose whose or that can't decide an item, over a root read through a named by key, a parent or an earlier line's alias, in a sentence under a for line, reads the root once, before any item / fails on an empty list with if any and says the items each count can't decide once, as it says them alone",
	"for / a count of or sum of whose whose or that can't decide an item, over a root read through a named by key, a parent or an earlier line's alias, in a sentence under a for line, reads the root once, before any item / with two items, says the items each count can't decide once, with no item of the line in front",
	"for / a for line whose second list has a named by key from $params that is missing / says the key once and then each item's list that fails whatever the key",
	"for / a named by key that is an alias of the for line, in the whose of its second list, is read before any item of that list, so it fails on an empty list too / fails the item of xs as unusable when the key x isn't text and as null when it's null, with es empty, and passes when it's text",
	"for / a named by key that is an alias of the for line, in the whose of its second list, is said for each item of the first list beside a second list that fails / fails as unusable when es is empty with no if any, saying es once and then the key for the item of xs that holds 3",
	"for / a named by key that is an alias of the for line, in the whose of its second list, is said for each item of the first list beside a second list that fails / fails as unusable when es is missing, saying es once and then the key for the item of xs that holds 3",
	"for / a named by key that is an alias of the for line, in the whose of its second list, is said for each item of the first list beside a second list that fails / fails as unusable when es is null, saying es once and then the key for the item of xs that holds 3",
	"for / a part that holds a list is walked by a whose in `count of m.ys whose v is in pl.z is 0` / the part holds an empty list and the list has an item",
	"for / a part that holds a list is walked in the whose of a for line and in a whose under it / an empty part fails as value",
	"for / a walk through a for line's alias leaves a root after the phrase to the assertion, and each item keeps its own cause and the items of its list / an item whose list holds five items without v",
	"for / the roots of the line's own whose come before the roots of its sentences, whatever their causes / $params.min is missing and says first, though $params.a has the worse cause",
	"members / count of member of a root that isn't an object, or that a key from outside the item names, on a for line over an empty list / fails on the root before any item, with or without if any, and says the empty list after it only without if any",
	"members / every member of on a for line whose whose reads a named by key from $params that isn't text, beside a member that fails on its own field / says the key once, before any member, and then the member that has its own problem",
	"messages / nothing hides a problem / the roots come first and then each item, and the row takes the worst cause",
	"named_by_key / a child subject's own name and a key after named by, in the condition of its own from line, reads the candidate's field / keeps a t whose own k names its own id in m",
	"named_by_key / the subject's name and a key after named by, in a plus in the condition of its own from line, reads the candidate's field / keeps a thing whose v is 1 plus what its own k names in m",
	"named_by_key / the subject's name and a key after named by, in the path of a count of in the condition of its own from line, reads the candidate's field / keeps a thing whose one t holds an entry of m that its own k names",
	"named_by_key / the subject's name and a key after named by, on the right of an every in the condition of its own from line, reads the candidate's field / keeps a thing whose every tv is the entry of its m that its own k names",
	"named_by_key / the subject's name and one key after it as the key of a named by, in the condition of its own from line, reads the candidate's field / keeps the thing whose own z names its v in m, and leaves out the one whose z names another value",
	"named_by_key / the subject's name with two keys after it as the key of a named by, in the condition of its own from line, reads the candidate's field / keeps a thing whose own key.z names its v in m",
	"named_by_key / the subject's name with two keys after it as the key of a named by, in the condition of its own from line, reads the candidate's field / leaves out a thing with no key as absent, and names thing.key.z",
	"named_by_key_b / a child subject's own name and two keys after named by, on the left of the condition of its own from line, reads the candidate's field / keeps a t whose own k.z names an entry of its m that is 1",
	"named_by_key_b / a key whose first name is both a for alias and a field of the subject reads the alias, which shadows the field / fails as value when the alias's key names the entry 2, though the subject's cfg.key names the entry 1",
	"named_by_key_b / a key whose first name is both a for alias and a field of the subject reads the alias, which shadows the field / passes when the alias's key names the entry 1, though the subject's cfg.key names the entry 2",
	"named_by_key_b / a parent subject's name and two keys after it, after named by in a check of the child, reads the parent's field / fails as absent when the artifact has no cfg, and names artifact.cfg.k",
	"named_by_key_b / a parent subject's name and two keys after it, after named by in a check of the child, reads the parent's field / passes when the artifact's cfg.k names the entry 1 of the t's m",
	"named_by_key_b / a part's alias and a key after it, after named by, reads the field of the part / fails as absent when the part has no x, as the path written out does, and names kp.x",
	"named_by_key_b / a part's alias and a key after it, after named by, reads the field of the part / passes when the part's x names the entry 1 of obj",
	"named_by_key_b / first of the subject's name as a key, in the condition of its own from line, reads an item of the candidate, so a candidate that isn't a list fails / fails as unusable when the thing is an object, and says it isn't a list",
	"named_by_key_b / item 1 of the subject's name as a key, in the condition of its own from line, reads an item of the candidate, so a candidate that isn't a list fails / fails as unusable when the thing is an object, and says it isn't a list",
	"named_by_key_b / the subject's name and a key after named by, on the left of the condition of its own from line, reads the candidate's field / keeps a thing whose own k names an entry of its m that is 1",
	"named_by_key_b / the subject's name and a key after named by, on the left of the condition of its own from line, reads the candidate's field / leaves out a thing with no k as absent, and names thing.k",
	"named_by_key_b / the subject's name and a key after named by, on the right of a some in the condition of its own from line, reads the candidate's field / keeps a thing with a tv that is the entry of its m that its own k names",
	"named_by_key_b / the subject's name and a key after named by, on the right of a sum of in the condition of its own from line, reads the candidate's field / keeps a thing whose ns add up to the entry of its m that its own k names",
	"named_by_key_b / the subject's name and a key after named by, on the right of a that in its own from line, reads the candidate's field / fails as unusable, because the thing is an object and the entry of its m that its own k names is a number",
	"named_by_key_b / the subject's name and a key in brackets, in the condition of its own from line, reads the candidate's field / keeps a thing whose v is the entry of its m that its own k names, and prints the brackets as named by",
	"named_by_key_b / the subject's name and two keys after named by, on the left of the condition of its own from line, reads the candidate's field / keeps a thing whose own key.z names an entry of its m that is 1",
	"parts / a part's alias on the right of a whose, with a part that is missing, null or not a list / fails closed for each thing, and never reads the items' own field instead",
	"sentences / a for alias on the right of a whose, with an alias that is null, text or an object / fails closed for each thing, and never reads the items' own field instead",
	"sentences / a named by key from the subject after a parent or an alias, inside a relative clause / fails as absent once when the subject has no k",
	"sentences / a root from $input or the subject itself read through a named by key from the subject, in a count of or a sum of over items, is said once on the assertion, and each item the clause can't read is said after it / puts the root on the assertion and gives an item entry only to the item the clause can't read",
	"sentences / a that of a count of that reads an earlier line's alias as the key, and the later line's alias only on the right of the comparison, can't decide an item, so it fails even when the later line has no item / fails on an empty xs with if any when item 2 of zw is not an object",
	"subjects / a count of inside the whose of a count of, whose named by key is a parent's name / reads the key from the parent, an object, which can't be a key, though each x has a field named artifact that is text",
	"subjects / days elapsed from … to … inside the whose of a count of, whose named by key is a parent's name / reads the key from the parent, an object, which can't be a key, though each x has a field named artifact that is text",
	"field_of / a count of a field in front of a list from $params with a whose that can't decide a test, named like a for alias, fails with the test's cause under a for line with if any / envs holds 5 and the test whose kind is null can't be decided, so the check fails as null",
	"field_of / a count of a field in front of a list of the subject with a whose that can't decide a test, named like a for alias, fails with the test's cause / a test whose kind is null can't be decided, so the check fails as null whatever the alias",
	"field_of / a count of a field of the alias in front of a list from $params with a whose reads the alias's field for each kept item / the alias holds no n, so d.n is missing for each kept test and the count fails as absent",
	"field_of / a count of a field read through a key from $params in front of a list of the subject with a whose, named like a for alias, counts what the alias holds at the key for each kept item / the alias holds no a, so the field is missing for each kept test and the count fails as absent",
	"field_of / a count of a field with a that in front of a list from $params with a whose, named like a for alias, keeps the tests by the alias's value / the alias is 1, which is not at least 3, so no kept test is left in and the count is 0, not 2, and the check fails as value",
	"field_of / a count of a field with a that in front of a list from $params with a whose, named like a for alias, keeps the tests by the alias's value / the alias is null, which the that can't decide, so the check fails as null",
	"field_of / a count of a field with a that in front of a list of the subject with a whose, named like a for alias, keeps the tests by the alias's value / the alias is 1, which is not at least 3, so no kept test is left in and the count is 0, not 2, and the check fails as value",
	"field_of / a count of a field with a that in front of a list of the subject with a whose, named like a for alias, keeps the tests by the alias's value / the alias is an object, which the that can't read as a number, so the check fails as unusable",
	"field_of / a count of a field with a that in front of a list of the subject with a whose, named like a for alias, keeps the tests by the alias's value / the alias is null, which the that can't decide for any kept test, so the check fails as null",
	"field_of / a count of a field with a that in front of a list of the subject with a whose, named like a for alias, keeps the tests by the alias's value / the alias is the text \"5\", which the that can't read as a number, so the check fails as unusable",
	"field_of / a sum of a field in front of a list from $input with a whose that can't decide a test, named like a for alias, fails with the test's cause / a test whose kind is null can't be decided, so the check fails as null whatever the alias",
	"field_of / a sum of a field in front of a list from $input with a whose that can't decide a test, named like a for alias, fails with the test's cause under a for line with if any / envs holds 5 and the test whose kind is null can't be decided, so the check fails as null",
	"field_of / a sum of a field in front of a list from $input with a whose, named like a for alias, adds up the alias for each kept item, whatever the alias holds / the alias is 3, so the two kept unit tests in the input add 3 each, the sum is 6 and the check fails as value",
	"field_of / a sum of a field in front of a list from $input with a whose, named like a for alias, adds up the alias for each kept item, whatever the alias holds / the alias is null, so the sum fails as null, as tally.sum says",
	"field_of / a sum of a field in front of a list from $input with a whose, named like a for alias, adds up the alias for each kept item, whatever the alias holds / the alias is the text \"5\", which isn't a number, so the sum fails as unusable",
	"field_of / a sum of a field in front of a list from $input with a whose, named like a for alias, adds up the alias for each kept item, whatever the alias holds / the second item of envs adds up to 6, so the check fails as value for that item only",
	"field_of / a sum of a field in front of a list from $params with a whose that can't decide a test with no kind, named like a for alias, fails as absent / a test with no kind can't be decided, so the check fails as absent whatever the alias",
	"field_of / a sum of a field in front of a list from $params with a whose that can't decide a test with no kind, named like a for alias, fails with the test's cause under a for line with if any / envs holds 5 and the test with no kind can't be decided, so the check fails as absent",
	"field_of / a sum of a field in front of a list from $params with a whose that can't decide a test, named like a for alias, fails with the test's cause / a test whose kind is null can't be decided, so the check fails as null whatever the alias",
	"field_of / a sum of a field in front of a list from $params with a whose that can't decide a test, named like a for alias, fails with the test's cause under a for line with if any / envs holds 5 and the test whose kind is null can't be decided, so the check fails as null",
	"field_of / a sum of a field in front of a list from $params with a whose, named like a for alias, adds up the alias for each kept item, whatever the alias holds / the alias is 3, so the two kept unit tests in the params add 3 each, the sum is 6 and the check fails as value",
	"field_of / a sum of a field in front of a list from $params with a whose, named like a for alias, adds up the alias for each kept item, whatever the alias holds / the alias is an object, which isn't a number, so the sum fails as unusable",
	"field_of / a sum of a field in front of a list from $params with a whose, named like a for alias, adds up the alias for each kept item, whatever the alias holds / the alias is null, so the sum fails as null, as tally.sum says, though the tests' own d are numbers",
	"field_of / a sum of a field in front of a list from $params with a whose, named like a for alias, adds up the alias for each kept item, whatever the alias holds / the alias is the text \"5\", which isn't a number, so the sum fails as unusable",
	"field_of / a sum of a field in front of a list from $params with a whose, named like a for alias, adds up the alias for each kept item, whatever the alias holds / the second item of envs adds up to 6, so the check fails as value for that item only",
	"field_of / a sum of a field in front of a list of the subject with a whose that can't decide a test, named like a for alias, fails with the test's cause under a for line with if any / envs holds 5 and the test whose kind is null can't be decided, so the check fails as null",
	"field_of / a sum of a field in front of a list of the subject with a whose, named like a for alias, adds up the alias for each kept item, whatever the alias holds / a test whose kind is null can't be decided by the whose, so the check fails as null with that test, whatever the alias",
	"field_of / a sum of a field in front of a list of the subject with a whose, named like a for alias, adds up the alias for each kept item, whatever the alias holds / a test with no kind can't be decided by the whose, so the check fails as absent with that test, whatever the alias",
	"field_of / a sum of a field in front of a list of the subject with a whose, named like a for alias, adds up the alias for each kept item, whatever the alias holds / only one test is kept, so the sum is 5 and the check fails as value",
	"field_of / a sum of a field in front of a list of the subject with a whose, named like a for alias, adds up the alias for each kept item, whatever the alias holds / the alias is -5, so each of the two kept unit tests adds -5, the sum is -10 and the check fails as value",
	"field_of / a sum of a field in front of a list of the subject with a whose, named like a for alias, adds up the alias for each kept item, whatever the alias holds / the alias is 3, so each of the two kept unit tests adds 3, the sum is 6 and the check fails as value, though the tests' own d add up to 2 and the e2e test is left out",
	"field_of / a sum of a field in front of a list of the subject with a whose, named like a for alias, adds up the alias for each kept item, whatever the alias holds / the alias is a list, which isn't a number, so the sum fails as unusable, though the tests' own d are numbers",
	"field_of / a sum of a field in front of a list of the subject with a whose, named like a for alias, adds up the alias for each kept item, whatever the alias holds / the alias is an object, which isn't a number, so the sum fails as unusable, though the tests' own d are numbers",
	"field_of / a sum of a field in front of a list of the subject with a whose, named like a for alias, adds up the alias for each kept item, whatever the alias holds / the alias is null, so each kept test adds null and the sum fails as null, as tally.sum says, though the tests' own d are numbers",
	"field_of / a sum of a field in front of a list of the subject with a whose, named like a for alias, adds up the alias for each kept item, whatever the alias holds / the alias is the text \"5\", which isn't a number, so the sum fails as unusable, though the tests' own d are numbers",
	"field_of / a sum of a field in front of a list of the subject with a whose, named like a for alias, adds up the alias for each kept item, whatever the alias holds / the second item of envs adds up to 6, so the check fails as value for that item only",
	"field_of / a sum of a field in front of a list of the subject with a whose, named like a for alias, adds up the alias for each kept item, whatever the alias holds / the second item of envs is null, so the check fails as null for that item only",
	"field_of / a sum of a field in front of a list of the subject with a whose, named like a for alias, under a for line with if any, has nothing to check when the list is empty / envs holds null, so the check fails as null",
	"field_of / a sum of a field in front of a list with a whose, named like a for alias, adds the alias as a decimal / the alias is 0.1, so the sum of two kept tests is 0.2, not 5, and the check fails as value",
	"field_of / a sum of a field in front of a list with a whose, named like a for alias, compared with is at least / the alias is 3, so the sum is 6 and the check fails as value",
	"field_of / a sum of a field in front of a list with a whose, named like a for alias, compared with is at most / the alias is 7, so the sum is 14 and the check fails as value",
	"field_of / a sum of a field in front of a list with a whose, named like a for alias, under a for line with some, passes when one item passes / the two items of envs add up to 6 and 8, so no item passes and the check fails as value",
	"field_of / a sum of a field named like the alias of the first item of a for line, adds up the first alias for each kept item, whatever the second list holds / envs holds 3 and others holds 1, so the sum is 6 and the check fails as value",
	"field_of / a sum of a field named like the alias of the first item of a for line, adds up the first alias for each kept item, whatever the second list holds / envs holds null and others holds 1, so the first alias is null and the check fails as null",
	"field_of / a sum of a field named like the alias of the second item of a for line, adds up the second alias for each kept item / others holds 1 and envs holds 3, so the sum is 6 and the check fails as value",
	"field_of / a sum of a field named like the alias of the second item of a for line, adds up the second alias for each kept item / others holds 1 and envs holds null, so the second alias is null and the check fails as null",
	"field_of / a sum of a field of the alias in front of a list from $params with a whose adds up the alias's field for each kept item / the alias holds no n, so d.n is missing for each kept test and the sum fails as absent",
	"field_of / a sum of a field of the alias in front of a list of the subject with a whose adds up the alias's field for each kept item / the alias holds an n of 3, so the sum is 6 and the check fails as value",
	"field_of / a sum of a field of the alias in front of a list of the subject with a whose adds up the alias's field for each kept item / the alias holds an n that is null, so the sum fails as null",
	"field_of / a sum of a field of the alias in front of a list of the subject with a whose adds up the alias's field for each kept item / the alias holds an n that is text, so the sum fails as unusable",
	"field_of / a sum of a field of the alias in front of a list of the subject with a whose adds up the alias's field for each kept item / the alias holds no n, so d.n is missing for each kept test and the sum fails as absent",
	"field_of / a sum of a field read through a key from $params in front of a list from $params with a whose, named like a for alias, adds up what the alias holds at the key for each kept item / the alias holds a null at a, so the sum fails as null",
	"field_of / a sum of a field read through a key from $params in front of a list from $params with a whose, named like a for alias, adds up what the alias holds at the key for each kept item / the alias holds no a, so the field is missing for each kept test in the params and the sum fails as absent",
	"field_of / a sum of a field read through a key from $params in front of a list of the subject with a whose, named like a for alias, adds up what the alias holds at the key for each kept item / the alias holds a null at a, so the sum fails as null",
	"field_of / a sum of a field read through a key from $params in front of a list of the subject with a whose, named like a for alias, adds up what the alias holds at the key for each kept item / the alias holds no a, so the field is missing for each kept test and the sum fails as absent",
	"field_of / a sum of a field read through a key from $params in front of a list of the subject with a whose, named like a for alias, adds up what the alias holds at the key for each kept item / the alias holds text at a, so the sum fails as unusable",
	"field_of / a sum of a field read through a key from $params in front of a list of the subject with a whose, named like a for alias, reads the key once before any item, so a key that isn't text fails it / $params.k is 3, which isn't text, so the check fails as unusable",
	"field_of / a sum of a field read through a key from $params in front of a list of the subject with a whose, named like a for alias, reads the key once before any item, so a missing key fails it / there are no params, so $params.k is missing and the check fails as absent",
	"field_of / a sum of a field read through a key from $params in front of a list of the subject with a whose, named like a for alias, reads the key once before any item, so a null key fails it / $params.k is null, so the check fails as null",
	"field_of / a sum of a field with a dot in front of a list from $params with a whose, named like a for alias, reads the field of each kept item and not the alias / the alias is 5 and the tests' own d add up to 2, so the check passes",
	"field_of / a sum of a field with a dot in front of a list from $params with a whose, named like a for alias, reads the field of each kept item and not the alias / the alias is null, which the sum never reads, and the tests' own d add up to 2, so the check passes",
	"field_of / a sum of a field with a dot in front of a list of the subject with a whose, named like a for alias, adds the tests' own field and not the alias / the alias is 5 but the dot makes d the tests' field, so the sum is 2, not 10, and the check fails as value",
	"field_of / a sum of a field with a dot in front of a list of the subject with a whose, named like a for alias, reads the field of each kept item and not the alias / the alias is 5 but the dot makes d the tests' field, so the two kept tests add 1 each, the sum is 2 and the check passes",
	"field_of / a sum of a field with a dot in front of a list of the subject with a whose, named like a for alias, reads the field of each kept item and not the alias / the alias is an object, which the sum never reads, so the check passes",
	"field_of / a sum of a field with a dot in front of a list of the subject with a whose, named like a for alias, reads the field of each kept item and not the alias / the alias is null, which the sum never reads, so the check passes",
	"field_of / a sum of a field with a that in front of a list from $params with a whose, named like a for alias, keeps the tests by the alias's value / the alias is 1, which is not at least 3, so no kept test is left in and the sum is 0, not 10, and the check fails as value",
	"field_of / a sum of a field with a that in front of a list from $params with a whose, named like a for alias, keeps the tests by the alias's value / the alias is null, which the that can't decide, so the check fails as null",
	"field_of / a sum of a field with a that in front of a list of the subject with a whose, named like a for alias, keeps the tests by the alias's value / the alias is 1, which is not at least 3, so no kept test is left in and the sum is 0, not 10, and the check fails as value",
	"field_of / a sum of a field with a that in front of a list of the subject with a whose, named like a for alias, keeps the tests by the alias's value / the alias is null, which the that can't decide, so the check fails as null",
	"field_of / a sum of a field with a that in front of a list of the subject with a whose, named like a for alias, keeps the tests by the alias's value / the alias is the text \"5\", which the that can't read as a number, so the check fails as unusable",
	"field_of / a sum of distinct of a field in front of a list of the subject with a whose, named like a for alias, takes the alias once / the alias is null, which is one value, and the sum fails as null",
	"field_of / a sum of distinct of a field in front of a list of the subject with a whose, named like a for alias, takes the alias once, not once for each kept item / the alias is 5 on each of the two kept unit tests, so it is taken once and the sum is 5, not 10, and the check fails as value",
	"field_of / a count of a field in front of a list of the subject with a whose, named like a for alias, counts once for each kept item / the alias is 5 and two tests are kept, so the count is 2, not 3, and the check fails as value",
	"field_of / a count of distinct of a field in front of a list of the subject with a whose, named like a for alias, counts the alias once, not once for each kept item / the alias is 5 on each of the two kept unit tests, so it is one value and the count is 1, not 2, and the check fails as value",
	"field_of / a sum of a field named like a for alias, in front of a list from the subject, with a whose that can't decide a test, says the test once before any item, on an empty list with if any too / envs is empty and the test whose kind is null can't be decided, so the check fails as null",
	"field_of / a sum of a field named like a for alias, in front of a list from the subject, with a whose that can't decide a test, says the test once before any item, on an empty list with if any too / envs is empty and the test with no kind can't be decided, so the check fails as absent",
	"field_of / a sum of a field named like a for alias, in front of a list from $params, with a whose that can't decide a test, says the test once before any item, on an empty list with if any too / envs is empty and the test whose kind is null can't be decided, so the check fails as null",
	"field_of / a sum of a field named like a for alias, in front of a list from $params, with a whose that can't decide a test with no kind, says the test once before any item, on an empty list with if any too / envs is empty and the test with no kind can't be decided, so the check fails as absent",
	"field_of / a sum of a field named like a for alias, in front of a list from $input, with a whose that can't decide a test, says the test once before any item, on an empty list with if any too / envs is empty and the test whose kind is null can't be decided, so the check fails as null",
	"field_of / a sum of a field named like a for alias, in front of a list from $input, with a whose that can't decide a test, says the test once before any item, on an empty list with if any too / envs is empty and the test with no kind can't be decided, so the check fails as absent",
	"field_of / a count of a field named like a for alias, in front of a list from the subject, with a whose that can't decide a test, says the test once before any item, on an empty list with if any too / envs is empty and the test whose kind is null can't be decided, so the check fails as null",
	"field_of / a count of a field named like a for alias, in front of a list from the subject, with a whose that can't decide a test, says the test once before any item, on an empty list with if any too / envs is empty and the test with no kind can't be decided, so the check fails as absent",
	"field_of / a count of a field named like a for alias, in front of a list from $params, with a whose that can't decide a test, says the test once before any item, on an empty list with if any too / envs is empty and the test whose kind is null can't be decided, so the check fails as null",
	"field_of / a count of a field named like a for alias, in front of a list from $params, with a whose that can't decide a test with no kind, says the test once before any item, on an empty list with if any too / envs is empty and the test with no kind can't be decided, so the check fails as absent",
	"field_of / a count of a field named like a for alias, in front of a list from $input, with a whose that can't decide a test, says the test once before any item, on an empty list with if any too / envs is empty and the test whose kind is null can't be decided, so the check fails as null",
	"field_of / a count of a field named like a for alias, in front of a list from $input, with a whose that can't decide a test, says the test once before any item, on an empty list with if any too / envs is empty and the test with no kind can't be decided, so the check fails as absent",
	"field_of / a sum of a field of a list compared with a for alias, with a whose that can't decide a test, says the test once before any item, on an empty list with if any too / envs is empty and the test whose kind is null can't be decided, so the check fails as null",
	"field_of / a sum of a field of a list compared with a for alias, with a whose that can't decide a test, says the test once before any item, on an empty list with if any too / envs is empty and the test with no kind can't be decided, so the check fails as absent",
	"field_of / a count of a field named like the alias of the first item of a two-line for with every on both lines reads the alias for each kept item, null included, with a count that the null alias doesn't give / the alias of the first item is null and xs holds one item, so the count is 2, not 3, and the check fails as value",
	"field_of / a count of a field named like the alias of the first item of a two-line for whose second line has if any reads the alias for each kept item, null included, with a count that the null alias doesn't give / the alias of the first item is null and xs holds one item, so the count is 2, not 3, and the check fails as value",
	"field_of / a count of a field named like the alias of the first item of a two-line for whose second line has if any reads the alias for each kept item, null included, with a count that the null alias doesn't give / the alias of the first item is null and xs is empty, so the count is 2, not 3, and the check fails as value",
	"field_of / a count of a field named like the alias of the first item of a two-line for whose first line is some reads the alias for each kept item, null included, with a count that the null alias doesn't give / the alias of the first item is null and xs holds one item, so the count is 2, not 3, and the check fails as value",
	"field_of / a count of a field named like the alias of the first item of a two-line for, as a count of distinct reads the alias for each kept item, null included, with a count that the null alias doesn't give / the alias of the first item is null and xs holds one item, so the count is 1, not 2, and the check fails as value",
	"field_of / a count of a field named like the alias of the first item of a two-line for, over a list from $params reads the alias for each kept item, null included, with a count that the null alias doesn't give / the alias of the first item is null and xs holds one item, so the count is 2, not 3, and the check fails as value",
	"field_of / a count of a field of the alias of the first item of a two-line for line counts a null field as a value, with a count the alias doesn't give / the alias of the first item holds a null n, which is a value, so the count is 2 and not 3, and the check fails as value",
	"field_of / a count of a field with a that, in front of a list of the subject with a whose that can't decide a test, under a for line with if any whose alias the that reads, says the test once before any item / envs is empty and the test whose kind is null can't be decided, so the check fails as null, said once with no item of envs in front",
	"field_of / a count of a field with a that, in front of a list of the subject with a whose that can't decide a test, under a for line with if any whose alias the that reads, says the test once before any item / envs holds 5 and the test whose kind is null can't be decided, so the check fails as null, said once with no item of envs in front",
	"field_of / a count of a field with a that, in front of a list of the subject with a whose that can't decide a test, under a for line with if any whose alias the that reads, says the test once before any item / envs is empty and the test with no kind can't be decided, so the check fails as absent, said once with no item of envs in front",
	"field_of / a sum of a field with a that, in front of a list of the subject with a whose that can't decide a test, under a for line with if any whose alias the that reads, says the test once before any item / envs is empty and the test whose kind is null can't be decided, so the check fails as null, said once with no item of envs in front",
	"field_of / a sum of a field with a that, in front of a list of the subject with a whose that can't decide a test, under a for line with if any whose alias the that reads, says the test once before any item / envs holds 5 and the test whose kind is null can't be decided, so the check fails as null, said once with no item of envs in front",
	"field_of / a sum of a field with a that, in front of a list of the subject with a whose that can't decide a test, under a for line with if any whose alias the that reads, says the test once before any item / envs is empty and the test with no kind can't be decided, so the check fails as absent, said once with no item of envs in front",
	"field_of / a count of a field of the alias in front of a list of the subject with a whose reads the alias's field for each kept item / the alias is 5, which isn't an object, so d.n fails as not_an_object, as the dot path does",
	"field_of / a count of a field of the alias in front of a list of the subject with a whose reads the alias's field for each kept item / the alias is null, which isn't an object, so d.n fails as not_an_object, as the dot path does",
	"field_of / a count of a field of the alias with a that, in front of a list of the subject with a whose that can't decide a test, under a for line with if any whose alias the that reads, says the test once before any item / envs is empty and the test whose kind is null can't be decided, so the check fails as null, said once with no item of envs in front",
	"field_of / a count of a field of the alias with a that, in front of a list of the subject with a whose that can't decide a test, under a for line with if any whose alias the that reads, says the test once before any item / envs is empty and the test with no kind can't be decided, so the check fails as absent, said once with no item of envs in front",
	"field_of / a count of a field other than the alias with a that that reads the alias, in front of a list of the subject with a whose that can't decide a test, under a for line with if any, says the test once before any item / envs is empty and the test whose kind is null can't be decided, so the check fails as null, said once with no item of envs in front",
	"field_of / a count of a field other than the alias with a that that reads the alias, in front of a list of the subject with a whose that can't decide a test, under a for line with if any, says the test once before any item / envs holds 5 and the test whose kind is null can't be decided, so the check fails as null, said once with no item of envs in front",
	"field_of / a count of a field other than the alias with a that that reads the alias, in front of a list of the subject with a whose that can't decide a test, under a for line with if any, says the test once before any item / envs is empty and the test with no kind can't be decided, so the check fails as absent, said once with no item of envs in front",
	"field_of / a count of a field with a that, in front of a list from $input with a whose that can't decide a test, under a for line with if any whose alias the that reads, says the test once before any item / envs is empty and the test whose kind is null can't be decided, so the check fails as null, said once with no item of envs in front",
	"field_of / a count of a field with a that, in front of a list from $input with a whose that can't decide a test, under a for line with if any whose alias the that reads, says the test once before any item / envs holds 5 and the test whose kind is null can't be decided, so the check fails as null, said once with no item of envs in front",
	"field_of / a count of a field with a that, in front of a list from $input with a whose that can't decide a test, under a for line with if any whose alias the that reads, says the test once before any item / envs is empty and the test with no kind can't be decided, so the check fails as absent, said once with no item of envs in front",
	"field_of / a count of a field with a that, in front of a list from $params with a whose that can't decide a test, under a for line with if any whose alias the that reads, says the test once before any item, with a test whose kind is null / envs is empty and the test whose kind is null can't be decided, so the check fails as null, said once with no item of envs in front",
	"field_of / a count of a field with a that, in front of a list from $params with a whose that can't decide a test, under a for line with if any whose alias the that reads, says the test once before any item, with a test whose kind is null / envs holds 5 and the test whose kind is null can't be decided, so the check fails as null, said once with no item of envs in front",
	"field_of / a count of a field with a that, in front of a list from $params with a whose that can't decide a test, under a for line with if any whose alias the that reads, says the test once before any item, with a test that has no kind / envs is empty and the test with no kind can't be decided, so the check fails as absent, said once with no item of envs in front",
	"field_of / a count of a field with a that, in front of a list from $params with a whose that can't decide a test, under a for line with if any whose alias the that reads, says the test once before any item, with a test that isn't an object / envs is empty and the test in the params is 7, which isn't an object, so the check fails as not_an_object, said once with no item of envs in front",
	"field_of / a count of a field with a that, in front of a list with a whose that can't decide a test, says every item the that and the whose can't decide, when the line has no item / envs is empty, the first test's e is text and the second test's kind is null, so the check fails as unusable and says both, in list order",
	"field_of / a sum of a field with a that, in front of a list with a whose that can't decide a test, says every item the that and the whose can't decide, when the line has no item / envs is empty, the first test's e is text and the second test's kind is null, so the check fails as unusable and says both, in list order",
	"field_of / a count of a field of a field with a that that reads the alias, under a for line with if any whose list is empty, says a test whose field can't be read once / envs is empty and e is a list whose item isn't an object, so the check fails as unusable, said once with no item of envs in front",
	"field_of / a count of a field of a field with a that that reads the alias, under a for line with if any whose list is empty, says a test whose field can't be read once / envs is empty and e is an object with no n, so the check fails as absent, said once with no item of envs in front",
	"field_of / a count of a field of a field with a that that reads the alias, under a for line with if any whose list is empty, says a test whose field can't be read once / envs is empty and e is text, which has no n, so the check fails as unusable, said once with no item of envs in front",
	"field_of / a count of a field of a field with a that that reads the alias, under a for line with if any whose list is empty, says a test whose field can't be read once / envs holds 5 and e is text, which has no n, so the check fails as unusable, said once with no item of envs in front",
	"field_of / a count of a field with a that that reads a bound for alias counts the values the alias decides, under every / the field is missing, which the that can't decide whatever the alias holds, so the check fails as absent",
	"field_of / a count of a field with a that that reads the alias, under a for line with if any, says a test with no field once, whatever envs holds / envs holds 5 and the test has no e, so the check fails as absent, said once with no item of envs in front",
	"field_of / a count of a field with a that that reads the alias, under a for line with if any, says a test with no field once, whatever envs holds / envs is empty and the test has no e, so the check fails as absent, said once with no item of envs in front",
	"field_of / a sum of a field with a that that reads the alias of the second line, under a two-line for whose second list is empty, makes no comparison / envs is empty and the field is missing, so the check fails as absent, said once with no item of the line in front",
	"field_of / a sum of a field with a that that reads the alias, under a for line with if any whose list is empty, makes no comparison / envs is empty and the field is missing, so the check fails as absent, said once with no item of envs in front",
	"field_of / a tally of a field in front of a list whose whose reads a for alias says the number it works out on the item of the line / one run of each suite, so each count is 1, and only the unit run has an n other than 2",
	"named_by_key / the subject's name and one key in the path of a count of on the left of a whose read the subject's field, in a check, a for item and after and whose / passes every check when the thing's k names the m of one w",
	"field_of / a tally of a field in front of a list whose whose reads $params through a named by key that is the for line's alias, under a for line whose list is empty, fails as value on the empty list and never reads the key / envs is empty, so no item reads the key or the path it names, and the check fails as value with envs is []",
	"field_of / a tally of a field in front of a list whose whose reads the for line's alias, under a for line with if any whose list is empty, has nothing to check and passes / envs is empty, so no item reads the alias or a path named by it, and each check passes with the row showing the line's list, the list the whose walks and the right side",
	"for / a key read from the item at m.k when the item is null or when m.k isn't text / names the null item once, then the item whose key isn't text",
	"for / a named by key that is an alias of the for line is read before any item of the counted list, so it fails on an empty list too / fails as unusable when the key x.k isn't text, even with es empty, because the key is read before any item",
	"for_lookup / a lookup read through the alias of an earlier item names the value of each item / fails as absent limit.days when the entry has no days",
	"for_lookup / a lookup read through the alias of an earlier item names the value of each item / fails as absent when limits has no entry for the severity of a finding, and names the lookup and the finding",
	"for_lookup / a lookup read through the alias of an earlier item names the value of each item / fails as null when f.severity is null",
	"for_lookup / a lookup read through the alias of an earlier item names the value of each item / fails as unusable when f.severity is a number",
	"for_lookup / a lookup read through the alias of an earlier item names the value of each item / fails as value for the finding over the days of its own entry, and names the item and limit.days",
	"for_lookup / a lookup read through the alias of an earlier item names the value of each item / fails as value on an empty findings, as an every does, and reads no lookup",
	"for_lookup / a lookup read through the alias of an earlier item names the value of each item / passes when every finding is within the days of the entry its severity names",
	"for_lookup / a lookup whose params hold no limits / fails as absent for each finding when $params.limits is missing, since the lookup reads its key from the finding",
	"for_lookup / a position in front of a lookup stays a pick of the list the lookup finds / a position in front picks the first item of the list the lookup finds, and passes when its v is 1",
	"for_lookup / a position in front of a lookup stays a pick of the list the lookup finds / a position in front picks the first item, and fails as value when its v is 2, whatever the others hold",
	"for_lookup / params that are not given, read through the lookup of a for line / read as missing params, as they are everywhere else: the lookup reads its key from m, so it is read with each item, through $params.q as through the whole params",
	"for_lookup / a lookup after the first item of a for line / fails as absent when the lookup finds nothing, so a check never passes because it has no item",
	"for_lookup_later / a first lookup, then a second lookup that reads a path from its alias / fails as absent when the first lookup finds nothing, and the second lookup is never read",
	"for_lookup_later / a first lookup, then a second lookup that reads a path from its alias / fails as absent when the second lookup finds no host for the subject's host field, and names that lookup",
	"for_lookup_later / a first lookup, then a second lookup that reads a path from its alias / fails as value when the host the second lookup finds is down",
	"for_lookup_later / a first lookup, then a second lookup that reads a path from its alias / passes when the second lookup reads its path from the first lookup's alias and finds a host that is up",
	"for_lookup_later / a later lookup on a line whose first item has a whose / fails as absent for a finding the whose keeps when it has no refs",
	"for_lookup_later / a later lookup on a line whose first item has a whose / reads the lookup only for the findings the whose keeps, so a finding it drops with no refs doesn't fail",
	"for_lookup_later / a later lookup on a line with if any / passes on an empty list because of if any, and reads no lookup",
	"for_lookup_later / a later lookup on a line with if any / still fails a lookup that finds nothing when the list isn't empty, so if any never lets a missing entry pass",
	"for_lookup_later / a later lookup on a some line / fails when the lookup of one finding finds nothing, even when another finding would satisfy the some",
	"for_lookup_later / a later lookup whose key is read from the input / fails as absent when the input has no key, and the finding's own field named like it is never read",
	"for_lookup_later / a later lookup whose key is read from the input / reads a key from the input for each finding's own refs, and passes",
	"for_lookup_later / a later lookup whose key is read from the params / fails as value for the finding whose entry has v 2, and names that finding only",
	"for_lookup_later / a later lookup whose key is read from the params / reads a key from the params for each finding's own refs, and passes",
	"for_lookup_later / a later lookup whose path starts at a part's alias / fails as absent for a finding when the part has no entry for its key, and names the lookup as written",
	"for_lookup_later / a later lookup whose path starts at a part's alias / reads a path that starts at a part's alias for each finding, and passes when the entry its key names has v 1",
	"for_lookup_later / a lookup after the first item whose path starts at the alias of the first item and whose key is a field of that item / fails as absent when the finding has no refs, so the lookup has nothing to read its key in",
	"for_lookup_later / a lookup after the first item whose path starts at the alias of the first item and whose key is a field of that item / fails as absent when the key of the finding is missing, and a lookup never finds something by default",
	"for_lookup_later / a lookup after the first item whose path starts at the alias of the first item and whose key is a field of that item / fails as absent when the refs of the finding has no entry for its key, and names the lookup and the key",
	"for_lookup_later / a lookup after the first item whose path starts at the alias of the first item and whose key is a field of that item / fails as not_an_object when the refs of the finding is a list, and the key is never read as a position",
	"for_lookup_later / a lookup after the first item whose path starts at the alias of the first item and whose key is a field of that item / fails as not_an_object when the refs of the finding is text, which can't take a key",
	"for_lookup_later / a lookup after the first item whose path starts at the alias of the first item and whose key is a field of that item / fails as null when the key of the finding is null",
	"for_lookup_later / a lookup after the first item whose path starts at the alias of the first item and whose key is a field of that item / fails as null when the refs of the finding is null",
	"for_lookup_later / a lookup after the first item whose path starts at the alias of the first item and whose key is a field of that item / fails as unusable when the key of the finding is a list",
	"for_lookup_later / a lookup after the first item whose path starts at the alias of the first item and whose key is a field of that item / fails as unusable when the key of the finding is a number, which is never read as a position",
	"for_lookup_later / a lookup after the first item whose path starts at the alias of the first item and whose key is a field of that item / fails as value for the finding whose own entry has v 2, and names that finding and r.v, not the other",
	"for_lookup_later / a lookup after the first item whose path starts at the alias of the first item and whose key is a field of that item / fails as value on an empty list, as an every does, and reads no lookup",
	"for_lookup_later / a lookup after the first item whose path starts at the alias of the first item and whose key is a field of that item / names each finding whose lookup fails, even when two findings have the same name and the same key",
	"for_lookup_later / a lookup after the first item whose path starts at the alias of the first item and whose key is a field of that item / names every finding that fails, in list order, each with the v of its own entry",
	"for_lookup_later / a lookup after the first item whose path starts at the alias of the first item and whose key is a field of that item / passes when the entry each finding's own key names, read in the finding's own refs, has v 1",
	"named_by_key / a field named by a key that is a path of two names reads the subject's field the key holds / fails as absent when cfg has no k",
	"named_by_key / a field named by a key that is a path of two names reads the subject's field the key holds / fails as absent when the key names a field the subject doesn't have",
	"named_by_key / a field named by a key that is a path of two names reads the subject's field the key holds / fails as null when cfg.k is null",
	"named_by_key / a field named by a key that is a path of two names reads the subject's field the key holds / fails as unusable when cfg is text, which can't take the key k",
	"named_by_key / a field named by a key that is a path of two names reads the subject's field the key holds / fails as unusable when cfg.k isn't text",
	"named_by_key / a field named by a key that is a path of two names reads the subject's field the key holds / fails as value, and says the key, when the field the key names holds another value",
	"named_by_key / a field named by a key that is a path of two names reads the subject's field the key holds / passes when the field the key names is the value, and the subject's own k stays unread",
	"named_by_key / a key of more than one name from a field of the subject, on a for line / fails as absent, once, when cfg has no key",
	"named_by_key / a key of more than one name from a field of the subject, on a for line / fails as unusable, once, when cfg.key isn't text",
	"named_by_key / a key of more than one name from a field of the subject, on a for line / fails as value for the item that isn't 5, and names it",
	"named_by_key / a key of more than one name from a field of the subject, on a for line / reads the key cfg.key holds from the subject, and walks the list the lookup finds",
	"named_by_key / a key of more than one name from a parent subject's name in a from line / a key that names another entry gives other subjects, and the check fails as value on them",
	"named_by_key / a key of more than one name from a parent subject's name in a from line / keeps the requirement and fails min_subjects as absent when pr has no a.b",
	"named_by_key / a key of more than one name from a parent subject's name in a from line / keeps the requirement and fails min_subjects as unusable when pr.a.b isn't text",
	"named_by_key / a key of more than one name from a parent subject's name in a from line / reads pr.a.b as the key of the from line, so the subjects are the tests of the entry it names",
	"named_by_key / a key of more than one name from an alias of a for line, read in a check / fails as absent when m has no entry for the key f.key holds",
	"named_by_key / a key of more than one name from an alias of a for line, read in a check / fails as unusable when f.key isn't text",
	"named_by_key / a key of more than one name from an alias of a for line, read in a check / fails as value, and says the key, when the entry it names is 2",
	"named_by_key / a key of more than one name from an alias of a for line, read in a check / reads the key f.key holds and passes when the entry it names is 1",
	"named_by_key / a key of more than one name from the subject's name inside a whose / fails as absent, once, when pr has no a",
	"named_by_key / a key of more than one name from the subject's name inside a whose / fails as unusable, once, when pr.a.b isn't text",
	"named_by_key / a key of more than one name from the subject's name inside a whose / fails as value, with the count, when two tests equal the entry",
	"named_by_key / a key of more than one name from the subject's name inside a whose / reads pr.a.b once, as the key, and counts the tests whose v equals the entry it names",
	"named_by_key / a key that is a path of two names read from the subject, a field and a key of it / fails as absent when cfg has no key",
	"named_by_key / a key that is a path of two names read from the subject, a field and a key of it / fails as absent when values has no such key, naming the values",
	"named_by_key / a key that is a path of two names read from the subject, a field and a key of it / fails as null when cfg.key is null",
	"named_by_key / a key that is a path of two names read from the subject, a field and a key of it / fails as unusable when cfg is text, which can't take the key key",
	"named_by_key / a key that is a path of two names read from the subject, a field and a key of it / fails as unusable when cfg.key isn't text",
	"named_by_key / a key that is a path of two names read from the subject, a field and a key of it / fails as value, and says the key, when the key it holds names another value",
	"named_by_key / a key that is a path of two names read from the subject, a field and a key of it / reads the key cfg.key holds, and shows cfg.key too",
	"requirements / a from line that is named by a param and then picks a position, with the param as text / fails min_subjects as unusable because a position needs a list, so the old reading of a text param no longer finds a subject",
	"row_parts / a count whose reads a null root through a key the item holds at key.z, a path of two names, says the root once on the assertion and each item that can't give the key as an entry / the root is null, one item has no key.z and one has a null key",
	"sentences / a for alias that holds an object, then a key of it after named by in a later item / the key after named by is all of r.k, so r.xs named by r.k reads the key r.k holds, and fails as unusable when it isn't text",
	"named_by_key / a grandparent subject's name with one key after it, after named by in the condition of a grandchild's from line, reads the grandparent's field / keeps a t whose v is the entry the grand's k names in its m",
	"named_by_key / a grandparent subject's name with one key after it, after named by in the condition of a grandchild's from line, reads the grandparent's field / leaves out a t as unusable when the grand's k isn't text, and names the grandparent's field",
	"named_by_key / a key of more than one name from a field of the candidate, in the condition of a from line, reads the candidate's field / keeps a thing whose cfg.key names its v in m",
	"named_by_key / a key of more than one name from a field of the candidate, in the condition of a from line, reads the candidate's field / leaves out a thing whose cfg.key names another value, and says the value it compared",
	"named_by_key / a key of more than one name from a field of the candidate, in the condition of a from line, reads the candidate's field / leaves out a thing with no cfg as absent, and names the key",
	"named_by_key / a parent subject's name with one key after it, after named by in the condition of a child's from line, reads the parent's field / keeps a t whose m names its own id by the artifact's k",
	"named_by_key / a parent subject's name with one key after it, after named by in the condition of a child's from line, reads the parent's field / leaves out each t as absent when the artifact has no k, and names the parent's field",
	"named_by_key_b / $refs list the path before named by, when it is missing (key k.z: one more name, z, after k) / lists the path before named by with null and where the read stopped, and the rows don't change",
	"named_by_key_b / $refs list the path before named by, when it is null (key k.z: one more name, z, after k) / lists the path before named by with null, and the rows don't change",
	"named_by_key_b / $refs list the path before named by, when it is of the wrong type (key k.z: one more name, z, after k) / lists the path before named by with what it read, and the rows don't change",
	"named_by_key_b / $refs list the path before named by, with its whole value (key k.z: one more name, z, after k) / lists the path before named by with its whole value, where it was read, and the rows don't change",
	"named_by_key_b / a count on an empty list whose whose reads a root through a key the item holds says only that root and has no number, whatever the phrase (key key.z: one more name, z, after key) / the root is null and the list is empty",
	"named_by_key_b / a count on an empty list whose whose reads a root through a key the item holds says only that root and has no number, whatever the phrase (key key.z: one more name, z, after key) / the root is text and the list is empty",
	"named_by_key_b / a count or every whose whose reads a root outside the item through a key the item holds says the root and then the list's own problem (key key.z: one more name, z, after key) / the root is null and the list is empty",
	"named_by_key_b / a count or every whose whose reads a root outside the item through a key the item holds says the root and then the list's own problem (key key.z: one more name, z, after key) / the root is null and the list is null",
	"named_by_key_b / a count whose whose compares the item's value with a root read through a key the item holds says the root once, first, and then each item whose own value it can't read (key key.z: one more name, z, after key) / the root is null and the items have the key.z but their own value is missing or null",
	"named_by_key_b / a count whose whose reads a root outside the item through a key the item holds says each item's own problems after the root, and stops after three problems (key key.z: one more name, z, after key) / the root is 3 and four items each have a problem, so the last one is counted (key holds an object with no z)",
	"named_by_key_b / a count whose whose reads a root outside the item through a key the item holds says each item's own problems after the root, and stops after three problems (key key.z: one more name, z, after key) / the root is missing and five items aren't objects, so the message stops after three problems",
	"named_by_key_b / a count whose whose reads a root outside the item through a key the item holds says each item's own problems after the root, and stops after three problems (key key.z: one more name, z, after key) / the root is null and an item's tags and v are of the wrong kind",
	"named_by_key_b / a count whose whose reads a root outside the item through a key the item holds says each item's own problems after the root, and stops after three problems (key key.z: one more name, z, after key) / the root is null and an item's tags mix kinds, so the count says what it says when the root reads",
	"named_by_key_b / a count whose whose reads a root outside the item through a key the item holds says each item's own problems after the root, and stops after three problems (key key.z: one more name, z, after key) / the root is null and the item's key.z and field print with a semicolon and a comma",
	"named_by_key_b / a count whose whose reads a root outside the item through a key the item holds says each item's own problems after the root, and stops after three problems (key key.z: one more name, z, after key, which is missing, null or not an object) / the root is 3 and four items each have a problem, so the last one is counted",
	"named_by_key_b / a count whose whose reads a root outside the item through a key the item holds, compared with is, says the root once and first (key key.z: one more name, z, after key) / the root is null, one item reads fine and another has neither the field nor the key.z",
	"named_by_key_b / a count whose whose reads a root outside the item through a key the item holds, compared with is, says the root once and first (key key.z: one more name, z, after key) / the root isn't an object and an item has neither the field nor the key.z, so the row takes the root's cause",
	"named_by_key_b / a count whose whose reads a root outside the item through a key the item holds, compared with is, says the root once and first (key key.z: one more name, z, after key) / the root isn't an object and the list is empty, so the root still fails the row",
	"named_by_key_b / a field step in an every lists the field right after the walked list (key k.z: one more name, z, after k) / after the list",
	"named_by_key_b / a field step lists the field right after the path that reads it (key k.z: one more name, z, after k) / on the left of a compare, before the other side",
	"named_by_key_b / a field step on the right of a compare lists the field right after the path that reads it (key k.z: one more name, z, after k) / after the other side",
	"named_by_key_b / a field step whose field can't be read (key k.z: one more name, z, after k) / a field that isn't text fails as unusable",
	"named_by_key_b / a field step whose field can't be read (key k.z: one more name, z, after k) / a missing field fails as absent (k holds an object with no z)",
	"named_by_key_b / a field step whose field can't be read (key k.z: one more name, z, after k, which is missing, null or not an object) / a field that isn't text fails as unusable",
	"named_by_key_b / a field step whose field can't be read (key k.z: one more name, z, after k, which is missing, null or not an object) / a missing field fails as absent",
	"named_by_key_b / a for alias read by a key (key key.z: one more name, z, after key) / names the alias in a failed sentence's inputs as the sentence writes it, with named by after it",
	"named_by_key_b / a from line whose whose compares an item's list with a root read through a key the item holds reads the part the key picks (key k.z: one more name, z, after k) / m holds a part under the key k.z names, so the subject is in scope and the check passes",
	"named_by_key_b / a key of more than one name from a field of the subject, on a for line (key cfg.key.z: one more name, z, after cfg.key) / fails as absent, once, when cfg has no key (cfg.key holds an object with no z)",
	"named_by_key_b / a key of more than one name from a field of the subject, on a for line (key cfg.key.z: one more name, z, after cfg.key) / fails as unusable, once, when cfg.key.z isn't text",
	"named_by_key_b / a key of more than one name from a field of the subject, on a for line (key cfg.key.z: one more name, z, after cfg.key) / fails as value for the item that isn't 5, and names it",
	"named_by_key_b / a key of more than one name from a field of the subject, on a for line (key cfg.key.z: one more name, z, after cfg.key) / reads the key cfg.key.z holds from the subject, and walks the list the lookup finds",
	"named_by_key_b / a key of more than one name from a field of the subject, on a for line (key cfg.key.z: one more name, z, after cfg.key, which is missing, null or not an object) / fails as absent, once, when cfg has no key",
	"named_by_key_b / a key of more than one name from a field of the subject, on a for line (key cfg.key.z: one more name, z, after cfg.key, which is missing, null or not an object) / fails as unusable, once, when cfg.key isn't text",
	"named_by_key_b / a key of more than one name from a parent subject's name in a from line (key pr.a.b.z: one more name, z, after pr.a.b) / a key that names another entry gives other subjects, and the check fails as value on them",
	"named_by_key_b / a key of more than one name from a parent subject's name in a from line (key pr.a.b.z: one more name, z, after pr.a.b) / keeps the requirement and fails min_subjects as absent when pr has no a.b (pr.a.b holds an object with no z)",
	"named_by_key_b / a key of more than one name from a parent subject's name in a from line (key pr.a.b.z: one more name, z, after pr.a.b) / keeps the requirement and fails min_subjects as unusable when pr.a.b.z isn't text",
	"named_by_key_b / a key of more than one name from a parent subject's name in a from line (key pr.a.b.z: one more name, z, after pr.a.b) / reads pr.a.b.z as the key of the from line, so the subjects are the tests of the entry it names",
	"named_by_key_b / a key of more than one name from a parent subject's name in a from line (key pr.a.b.z: one more name, z, after pr.a.b, which is missing, null or not an object) / keeps the requirement and fails min_subjects as absent when pr has no a.b",
	"named_by_key_b / a key of more than one name from a parent subject's name in a from line (key pr.a.b.z: one more name, z, after pr.a.b, which is missing, null or not an object) / keeps the requirement and fails min_subjects as unusable when pr.a.b isn't text",
	"named_by_key_b / a key of more than one name from an alias of a for line, read in a check (key f.key.z: one more name, z, after f.key) / fails as absent when m has no entry for the key f.key.z holds",
	"named_by_key_b / a key of more than one name from an alias of a for line, read in a check (key f.key.z: one more name, z, after f.key) / fails as unusable when f.key.z isn't text",
	"named_by_key_b / a key of more than one name from an alias of a for line, read in a check (key f.key.z: one more name, z, after f.key) / fails as value, and says the key, when the entry it names is 2",
	"named_by_key_b / a key of more than one name from an alias of a for line, read in a check (key f.key.z: one more name, z, after f.key) / reads the key f.key.z holds and passes when the entry it names is 1",
	"named_by_key_b / a key of more than one name from an alias of a for line, read in a check (key f.key.z: one more name, z, after f.key, which is missing, null or not an object) / fails as unusable when f.key isn't text",
	"named_by_key_b / a key of more than one name from the subject's name inside a whose (key pr.a.b.z: one more name, z, after pr.a.b) / fails as absent, once, when pr has no a",
	"named_by_key_b / a key of more than one name from the subject's name inside a whose (key pr.a.b.z: one more name, z, after pr.a.b) / fails as unusable, once, when pr.a.b.z isn't text",
	"named_by_key_b / a key of more than one name from the subject's name inside a whose (key pr.a.b.z: one more name, z, after pr.a.b) / fails as value, with the count, when two tests equal the entry",
	"named_by_key_b / a key of more than one name from the subject's name inside a whose (key pr.a.b.z: one more name, z, after pr.a.b) / reads pr.a.b.z once, as the key, and counts the tests whose v equals the entry it names",
	"named_by_key_b / a key of more than one name from the subject's name inside a whose (key pr.a.b.z: one more name, z, after pr.a.b, which is missing, null or not an object) / fails as unusable, once, when pr.a.b isn't text",
	"named_by_key_b / a lookup as the first item, with its key read from a field of the subject (key severity.z: one more name, z, after severity) / fails as absent when limits has no entry for the severity.z, and the sentence is not run",
	"named_by_key_b / a lookup as the first item, with its key read from a field of the subject (key severity.z: one more name, z, after severity) / fails as value, and says both numbers, when the age is over the days",
	"named_by_key_b / a lookup as the first item, with its key read from a field of the subject (key severity.z: one more name, z, after severity) / passes when the age is within the days of the entry the subject's severity.z names",
	"named_by_key_b / a lookup read through the alias of an earlier item names the value of each item (key f.severity.z: one more name, z, after f.severity) / fails as absent limit.days when the entry has no days",
	"named_by_key_b / a lookup read through the alias of an earlier item names the value of each item (key f.severity.z: one more name, z, after f.severity) / fails as absent when limits has no entry for the severity of a finding, and names the lookup and the finding",
	"named_by_key_b / a lookup read through the alias of an earlier item names the value of each item (key f.severity.z: one more name, z, after f.severity) / fails as null when f.severity.z is null",
	"named_by_key_b / a lookup read through the alias of an earlier item names the value of each item (key f.severity.z: one more name, z, after f.severity) / fails as unusable when f.severity.z is a number",
	"named_by_key_b / a lookup read through the alias of an earlier item names the value of each item (key f.severity.z: one more name, z, after f.severity) / fails as value for the finding over the days of its own entry, and names the item and limit.days",
	"named_by_key_b / a lookup read through the alias of an earlier item names the value of each item (key f.severity.z: one more name, z, after f.severity) / fails as value on an empty findings, as an every does, and reads no lookup",
	"named_by_key_b / a lookup read through the alias of an earlier item names the value of each item (key f.severity.z: one more name, z, after f.severity) / passes when every finding is within the days of the entry its severity names",
	"named_by_key_b / a lookup read through the alias of an earlier item names the value of each item (key f.severity.z: one more name, z, after f.severity, which is missing, null or not an object) / fails as null when f.severity is null",
	"named_by_key_b / a lookup read through the alias of an earlier item names the value of each item (key f.severity.z: one more name, z, after f.severity, which is missing, null or not an object) / fails as unusable when f.severity is a number",
	"named_by_key_b / a lookup, then an every over the value it finds (key env.z: one more name, z, after env) / fails as absent when envs has no entry for the env.z, and the second item is never walked",
	"named_by_key_b / a lookup, then an every over the value it finds (key env.z: one more name, z, after env) / fails as value, and names the host of the entry, when a host is down",
	"named_by_key_b / a lookup, then an every over the value it finds (key env.z: one more name, z, after env) / passes when every host of the entry the subject's env.z names is up",
	"named_by_key_b / a named by key on the right of every, after a part, a parent, an alias, $params or $input (key k.z: one more name, z, after k) / fails as absent once, naming the key, when the subject has no such key, whatever the items hold (k holds an object with no z)",
	"named_by_key_b / a named by key on the right of every, after a part, a parent, an alias, $params or $input (key k.z: one more name, z, after k) / fails as null once when the subject's key is null",
	"named_by_key_b / a named by key on the right of every, after a part, a parent, an alias, $params or $input (key k.z: one more name, z, after k) / fails as unusable once when the subject's key isn't text",
	"named_by_key_b / a named by key on the right of every, after a part, a parent, an alias, $params or $input (key k.z: one more name, z, after k) / reads the subject's key, not the item's",
	"named_by_key_b / a named by key on the right of every, after a part, a parent, an alias, $params or $input (key k.z: one more name, z, after k, which is missing, null or not an object) / fails as absent once, naming the key, when the subject has no such key, whatever the items hold",
	"named_by_key_b / a named by key on the right of every, after a part, a parent, an alias, $params or $input (key k.z: one more name, z, after k, which is missing, null or not an object) / fails as null once when the subject's key is null",
	"named_by_key_b / a named by key on the right of every, after a part, a parent, an alias, $params or $input (key k.z: one more name, z, after k, which is missing, null or not an object) / fails as unusable once when the subject's key isn't text",
	"named_by_key_b / a named by key on the right of some in a from line's condition (key k.z: one more name, z, after k) / reads the candidate's key, not the item's, and leaves out a candidate without one as absent (k holds an object with no z)",
	"named_by_key_b / a named by key on the right of some in a from line's condition (key k.z: one more name, z, after k, which is missing, null or not an object) / reads the candidate's key, not the item's, and leaves out a candidate without one as absent",
	"named_by_key_b / a named by on the right of every that can't be read (key k.z: one more name, z, after k) / names the key that is missing",
	"named_by_key_b / a named by on the right of every that can't be read (key k.z: one more name, z, after k) / names the key that is null when m is there",
	"named_by_key_b / a named by on the right of every that can't be read (key k.z: one more name, z, after k) / names the key that is null, as the plain check does, when m is null too",
	"named_by_key_b / a named by on the right of every that can't be read (key k.z: one more name, z, after k, which is missing, null or not an object) / names the key that is null when m is there",
	"named_by_key_b / a named by on the right of every that can't be read (key k.z: one more name, z, after k, which is missing, null or not an object) / names the key that is null, as the plain check does, when m is null too",
	"named_by_key_b / a one-line some whose parent path is named by a bare name, read from the subject, and the lookup is the value (key k.z: one more name, z, after k) / fails as absent when the subject has no such field, even when each item has one, and lists the path and the key (k holds an object with no z)",
	"named_by_key_b / a one-line some whose parent path is named by a bare name, read from the subject, and the lookup is the value (key k.z: one more name, z, after k) / passes on the subject's key, even when the item's key names another value",
	"named_by_key_b / a one-line some whose parent path is named by a bare name, read from the subject, and the lookup is the value (key k.z: one more name, z, after k, which is missing, null or not an object) / fails as absent when the subject has no such field, even when each item has one, and lists the path and the key",
	"named_by_key_b / a part read through the item's own key on the value side of a whose, in a one-line every, is said once, with no item in front, when each item has the key (key key.z: one more name, z, after key) / fails as absent naming pm once when the part is missing",
	"named_by_key_b / a part read through the item's own key on the value side of a whose, in a one-line every, is said once, with no item in front, when each item has the key (key key.z: one more name, z, after key) / fails as null naming pm once when the part is null",
	"named_by_key_b / a path read with named by on the right is listed after the field and before the key (key k.z: one more name, z, after k) / lists the list under the key and the key",
	"named_by_key_b / a path that meets null partway along, from each root (key k.z: one more name, z, after k) / fails as null and names the step that is null",
	"named_by_key_b / a path that meets something missing or of the wrong type partway along, from each root (key k.z: one more name, z, after k) / fails as absent when it's missing, as before",
	"named_by_key_b / a path that meets something missing or of the wrong type partway along, from each root (key k.z: one more name, z, after k) / fails as unusable when it's text, as before",
	"named_by_key_b / a plus whose count on an empty list reads a root through a key the item holds leaves out the number of that count only (key key.z: one more name, z, after key) / the root is null and the list is empty",
	"named_by_key_b / a root read through the item's own key on the value side of any phrase in the whose of a one-line every or some is read before any item and said once, with no item in front (key key.z: one more name, z, after key) / fails as absent naming the root once when tests has an item",
	"named_by_key_b / a root read through the item's own key on the value side of any phrase in the whose of a one-line every or some is read before any item and said once, with no item in front (key key.z: one more name, z, after key) / fails as absent naming the root when tests is empty, and says the empty list too where it fails the check",
	"named_by_key_b / a that between the field and of with a position in words in a key from a field of the subject is written wrong: first of / is written wrong, because the position in the key is an of on the right side of the that",
	"named_by_key_b / a that between the field and of with a position in words in a key on its right side is written wrong: item 2 of / is written wrong, because the position in the key is an of on the right side of the that",
	"named_by_key_b / an every or some whose whose reads a root from $input through a key the item holds fails on the root, said once, when each item reads fine (key key.z: one more name, z, after key) / the root is an empty list",
	"named_by_key_b / an every or some whose whose reads a root from $input through a key the item holds fails on the root, said once, when each item reads fine (key key.z: one more name, z, after key) / the root is missing",
	"named_by_key_b / an every whose whose reads a field of the subject through a key the item holds says the field once and first (key key.z: one more name, z, after key) / the field is null and the first item is null",
	"named_by_key_b / distinct with a named by key on the right (key k.z: one more name, z, after k) / gives the same verdict with the copies the other way round",
	"named_by_key_b / distinct with a named by key on the right (key k.z: one more name, z, after k) / reads the subject's key, so it doesn't depend on which copy is kept",
	"named_by_key_b / is null on a path whose named by key is a field that is null (key k.z: one more name, z, after k) / fails as null, because a field that can't be read never lets a check pass, while a null value on the path passes",
	"named_by_key_b / is null on a path whose named by key is a field that is null (key k.z: one more name, z, after k, which is missing, null or not an object) / fails as null, because a field that can't be read never lets a check pass, while a null value on the path passes",
	"named_by_key_b / named by a field (key k.z: one more name, z, after k) / the subject's field picks the key, in a one-line every too, inside a whose the item's does, and a for name hides a field with the same name",
	"named_by_key_b / named by a field (key k.z: one more name, z, after k, which is missing, null or not an object) / the subject's field picks the key, in a one-line every too, inside a whose the item's does, and a for name hides a field with the same name",
	"parts / a part whose named by key starts at a field of the subject is written wrong with more than one key after it too / fails $well_formed, because a part's key starts at $params or $input, though cfg names a key whose k and z hold 1",
}

_topic_cases(topic) := json.unmarshal(replace(json.marshal(data.spec.cases[topic]), "{{spec}}", ergo._spec))

failures := union({_topic_failures(topic) | some topic, _ in data.spec.cases})

_topic_failures(topic) := _failures(topic, _topic_cases(topic))

_failures(topic, groups) := {concat(" / ", [topic, group.description, c.description]) |
	some group in groups
	some c in group.cases
	not _passes(group, c)
	print(_failure_text(topic, group, c))
}

_failure_text(topic, group, c) := concat("\n", [
	concat(" / ", [topic, group.description, c.description]),
	"expected:",
	json.marshal_with_options(object.remove(c, ["description"]), {"pretty": true}),
	"actual:",
	json.marshal_with_options(_report(group, c), {"pretty": true}),
])

_known_in(topic) := known_differences & _case_names(topic)

_compiled_differences(topic) := _differences_compiled(topic, _topic_cases(topic))

_differences_compiled(topic, groups) := {concat(" / ", [topic, group.description, c.description]) |
	some group in groups
	form := json.unmarshal(json.marshal(ergo.compile(group.policy)))
	some c in group.cases
	ergo.report(c.input, form, object.get(group, "params", {})) != _report(group, c)
}

_case_names(topic) := {concat(" / ", [topic, group.description, c.description]) |
	some group in _topic_cases(topic)
	some c in group.cases
}

test_every_known_difference_names_a_case if known_differences - union({_case_names(topic) | some topic, _ in data.spec.cases}) == set()

_tested_topics := {"any_of", "compare", "compare_time", "contains", "date_time", "deep_walks", "derived", "distinct", "equals", "field_named_by", "field_of", "for", "for_lookup", "for_lookup_later", "ids", "ignoring", "in", "list_items", "list_starts", "members", "messages", "missing", "named_by_key", "named_by_key_b", "non_empty_string", "parts", "patterns", "present", "range", "requirements", "row_parts", "sentences", "subject_name", "subjects", "that", "walks"}

test_every_folder_of_cases_has_a_test_of_its_own if {t | some t, _ in data.spec.cases} == _tested_topics

test_the_any_of_cases_pass if {
	_topic_failures("any_of") == _known_in("any_of")
	_compiled_differences("any_of") == set()
}

test_the_compare_cases_pass if {
	_topic_failures("compare") == _known_in("compare")
	_compiled_differences("compare") == set()
}

test_the_compare_time_cases_pass if {
	_topic_failures("compare_time") == _known_in("compare_time")
	_compiled_differences("compare_time") == set()
}

test_the_ignoring_cases_pass_part_1_of_3 if _case_part_passes("ignoring", 0, 3)

test_the_ignoring_cases_pass_part_2_of_3 if _case_part_passes("ignoring", 1, 3)

test_the_ignoring_cases_pass_part_3_of_3 if _case_part_passes("ignoring", 2, 3)

test_the_ignoring_cases_pass_compiled_part_1_of_3 if _differences_compiled("ignoring", _case_part("ignoring", 0, 3)) == set()

test_the_ignoring_cases_pass_compiled_part_2_of_3 if _differences_compiled("ignoring", _case_part("ignoring", 1, 3)) == set()

test_the_ignoring_cases_pass_compiled_part_3_of_3 if _differences_compiled("ignoring", _case_part("ignoring", 2, 3)) == set()

test_the_contains_cases_pass if {
	_topic_failures("contains") == _known_in("contains")
	_compiled_differences("contains") == set()
}

test_the_date_time_cases_pass if {
	_topic_failures("date_time") == _known_in("date_time")
	_compiled_differences("date_time") == set()
}

test_the_deep_walks_cases_pass if {
	_topic_failures("deep_walks") == _known_in("deep_walks")
	_compiled_differences("deep_walks") == set()
}

test_the_distinct_cases_pass_part_1_of_20 if _case_part_passes("distinct", 0, 20)

test_the_distinct_cases_pass_part_2_of_20 if _case_part_passes("distinct", 1, 20)

test_the_distinct_cases_pass_part_3_of_20 if _case_part_passes("distinct", 2, 20)

test_the_distinct_cases_pass_part_4_of_20 if _case_part_passes("distinct", 3, 20)

test_the_distinct_cases_pass_part_5_of_20 if _case_part_passes("distinct", 4, 20)

test_the_distinct_cases_pass_part_6_of_20 if _case_part_passes("distinct", 5, 20)

test_the_distinct_cases_pass_part_7_of_20 if _case_part_passes("distinct", 6, 20)

test_the_distinct_cases_pass_part_8_of_20 if _case_part_passes("distinct", 7, 20)

test_the_distinct_cases_pass_part_9_of_20 if _case_part_passes("distinct", 8, 20)

test_the_distinct_cases_pass_part_10_of_20 if _case_part_passes("distinct", 9, 20)

test_the_distinct_cases_pass_part_11_of_20 if _case_part_passes("distinct", 10, 20)

test_the_distinct_cases_pass_part_12_of_20 if _case_part_passes("distinct", 11, 20)

test_the_distinct_cases_pass_part_13_of_20 if _case_part_passes("distinct", 12, 20)

test_the_distinct_cases_pass_part_14_of_20 if _case_part_passes("distinct", 13, 20)

test_the_distinct_cases_pass_part_15_of_20 if _case_part_passes("distinct", 14, 20)

test_the_distinct_cases_pass_part_16_of_20 if _case_part_passes("distinct", 15, 20)

test_the_distinct_cases_pass_part_17_of_20 if _case_part_passes("distinct", 16, 20)

test_the_distinct_cases_pass_part_18_of_20 if _case_part_passes("distinct", 17, 20)

test_the_distinct_cases_pass_part_19_of_20 if _case_part_passes("distinct", 18, 20)

test_the_distinct_cases_pass_part_20_of_20 if _case_part_passes("distinct", 19, 20)

test_the_distinct_cases_pass_compiled_part_1_of_20 if _differences_compiled("distinct", _case_part("distinct", 0, 20)) == set()

test_the_distinct_cases_pass_compiled_part_2_of_20 if _differences_compiled("distinct", _case_part("distinct", 1, 20)) == set()

test_the_distinct_cases_pass_compiled_part_3_of_20 if _differences_compiled("distinct", _case_part("distinct", 2, 20)) == set()

test_the_distinct_cases_pass_compiled_part_4_of_20 if _differences_compiled("distinct", _case_part("distinct", 3, 20)) == set()

test_the_distinct_cases_pass_compiled_part_5_of_20 if _differences_compiled("distinct", _case_part("distinct", 4, 20)) == set()

test_the_distinct_cases_pass_compiled_part_6_of_20 if _differences_compiled("distinct", _case_part("distinct", 5, 20)) == set()

test_the_distinct_cases_pass_compiled_part_7_of_20 if _differences_compiled("distinct", _case_part("distinct", 6, 20)) == set()

test_the_distinct_cases_pass_compiled_part_8_of_20 if _differences_compiled("distinct", _case_part("distinct", 7, 20)) == set()

test_the_distinct_cases_pass_compiled_part_9_of_20 if _differences_compiled("distinct", _case_part("distinct", 8, 20)) == set()

test_the_distinct_cases_pass_compiled_part_10_of_20 if _differences_compiled("distinct", _case_part("distinct", 9, 20)) == set()

test_the_distinct_cases_pass_compiled_part_11_of_20 if _differences_compiled("distinct", _case_part("distinct", 10, 20)) == set()

test_the_distinct_cases_pass_compiled_part_12_of_20 if _differences_compiled("distinct", _case_part("distinct", 11, 20)) == set()

test_the_distinct_cases_pass_compiled_part_13_of_20 if _differences_compiled("distinct", _case_part("distinct", 12, 20)) == set()

test_the_distinct_cases_pass_compiled_part_14_of_20 if _differences_compiled("distinct", _case_part("distinct", 13, 20)) == set()

test_the_distinct_cases_pass_compiled_part_15_of_20 if _differences_compiled("distinct", _case_part("distinct", 14, 20)) == set()

test_the_distinct_cases_pass_compiled_part_16_of_20 if _differences_compiled("distinct", _case_part("distinct", 15, 20)) == set()

test_the_distinct_cases_pass_compiled_part_17_of_20 if _differences_compiled("distinct", _case_part("distinct", 16, 20)) == set()

test_the_distinct_cases_pass_compiled_part_18_of_20 if _differences_compiled("distinct", _case_part("distinct", 17, 20)) == set()

test_the_distinct_cases_pass_compiled_part_19_of_20 if _differences_compiled("distinct", _case_part("distinct", 18, 20)) == set()

test_the_distinct_cases_pass_compiled_part_20_of_20 if _differences_compiled("distinct", _case_part("distinct", 19, 20)) == set()

test_the_equals_cases_pass if {
	_topic_failures("equals") == _known_in("equals")
	_compiled_differences("equals") == set()
}

test_the_field_of_cases_pass_part_1_of_6 if _case_part_passes("field_of", 0, 6)

test_the_field_of_cases_pass_part_2_of_6 if _case_part_passes("field_of", 1, 6)

test_the_field_of_cases_pass_part_3_of_6 if _case_part_passes("field_of", 2, 6)

test_the_field_of_cases_pass_part_4_of_6 if _case_part_passes("field_of", 3, 6)

test_the_field_of_cases_pass_part_5_of_6 if _case_part_passes("field_of", 4, 6)

test_the_field_of_cases_pass_part_6_of_6 if _case_part_passes("field_of", 5, 6)

test_the_field_of_cases_pass_compiled_part_1_of_6 if _differences_compiled("field_of", _case_part("field_of", 0, 6)) == set()

test_the_field_of_cases_pass_compiled_part_2_of_6 if _differences_compiled("field_of", _case_part("field_of", 1, 6)) == set()

test_the_field_of_cases_pass_compiled_part_3_of_6 if _differences_compiled("field_of", _case_part("field_of", 2, 6)) == set()

test_the_field_of_cases_pass_compiled_part_4_of_6 if _differences_compiled("field_of", _case_part("field_of", 3, 6)) == set()

test_the_field_of_cases_pass_compiled_part_5_of_6 if _differences_compiled("field_of", _case_part("field_of", 4, 6)) == set()

test_the_field_of_cases_pass_compiled_part_6_of_6 if _differences_compiled("field_of", _case_part("field_of", 5, 6)) == set()

test_the_field_of_parts_hold_every_field_of_case if {
	sum([count(g.cases) | some i in numbers.range(0, 5); some g in _case_part("field_of", i, 6)]) == sum([count(g.cases) | some g in _topic_cases("field_of")])
}

test_the_field_named_by_cases_pass if {
	_topic_failures("field_named_by") == _known_in("field_named_by")
	_compiled_differences("field_named_by") == set()
}

test_the_in_cases_pass_part_1_of_4 if _part_passes("in", 0, 4)

test_the_in_cases_pass_compiled_part_1_of_4 if _differences_compiled("in", _part("in", 0, 4)) == set()

test_the_in_cases_pass_part_2_of_4 if _part_passes("in", 1, 4)

test_the_in_cases_pass_compiled_part_2_of_4 if _differences_compiled("in", _part("in", 1, 4)) == set()

test_the_in_cases_pass_part_3_of_4 if _part_passes("in", 2, 4)

test_the_in_cases_pass_compiled_part_3_of_4 if _differences_compiled("in", _part("in", 2, 4)) == set()

test_the_in_cases_pass_part_4_of_4 if _part_passes("in", 3, 4)

test_the_in_cases_pass_compiled_part_4_of_4 if _differences_compiled("in", _part("in", 3, 4)) == set()

test_the_list_items_cases_pass_part_1_of_6 if _case_part_passes("list_items", 0, 6)

test_the_list_items_cases_pass_part_2_of_6 if _case_part_passes("list_items", 1, 6)

test_the_list_items_cases_pass_part_3_of_6 if _case_part_passes("list_items", 2, 6)

test_the_list_items_cases_pass_part_4_of_6 if _case_part_passes("list_items", 3, 6)

test_the_list_items_cases_pass_part_5_of_6 if _case_part_passes("list_items", 4, 6)

test_the_list_items_cases_pass_part_6_of_6 if _case_part_passes("list_items", 5, 6)

test_the_list_items_cases_pass_compiled_part_1_of_6 if _differences_compiled("list_items", _case_part("list_items", 0, 6)) == set()

test_the_list_items_cases_pass_compiled_part_2_of_6 if _differences_compiled("list_items", _case_part("list_items", 1, 6)) == set()

test_the_list_items_cases_pass_compiled_part_3_of_6 if _differences_compiled("list_items", _case_part("list_items", 2, 6)) == set()

test_the_list_items_cases_pass_compiled_part_4_of_6 if _differences_compiled("list_items", _case_part("list_items", 3, 6)) == set()

test_the_list_items_cases_pass_compiled_part_5_of_6 if _differences_compiled("list_items", _case_part("list_items", 4, 6)) == set()

test_the_list_items_cases_pass_compiled_part_6_of_6 if _differences_compiled("list_items", _case_part("list_items", 5, 6)) == set()

test_the_list_starts_cases_pass_part_1_of_6 if _case_part_passes("list_starts", 0, 6)

test_the_list_starts_cases_pass_part_2_of_6 if _case_part_passes("list_starts", 1, 6)

test_the_list_starts_cases_pass_part_3_of_6 if _case_part_passes("list_starts", 2, 6)

test_the_list_starts_cases_pass_part_4_of_6 if _case_part_passes("list_starts", 3, 6)

test_the_list_starts_cases_pass_part_5_of_6 if _case_part_passes("list_starts", 4, 6)

test_the_list_starts_cases_pass_part_6_of_6 if _case_part_passes("list_starts", 5, 6)

test_the_list_starts_cases_pass_compiled_part_1_of_6 if _differences_compiled("list_starts", _case_part("list_starts", 0, 6)) == set()

test_the_list_starts_cases_pass_compiled_part_2_of_6 if _differences_compiled("list_starts", _case_part("list_starts", 1, 6)) == set()

test_the_list_starts_cases_pass_compiled_part_3_of_6 if _differences_compiled("list_starts", _case_part("list_starts", 2, 6)) == set()

test_the_list_starts_cases_pass_compiled_part_4_of_6 if _differences_compiled("list_starts", _case_part("list_starts", 3, 6)) == set()

test_the_list_starts_cases_pass_compiled_part_5_of_6 if _differences_compiled("list_starts", _case_part("list_starts", 4, 6)) == set()

test_the_list_starts_cases_pass_compiled_part_6_of_6 if _differences_compiled("list_starts", _case_part("list_starts", 5, 6)) == set()

test_the_subject_name_cases_pass_part_1_of_4 if _part_passes("subject_name", 0, 4)

test_the_subject_name_cases_pass_part_2_of_4 if _part_passes("subject_name", 1, 4)

test_the_subject_name_cases_pass_part_3_of_4 if _part_passes("subject_name", 2, 4)

test_the_subject_name_cases_pass_part_4_of_4 if _part_passes("subject_name", 3, 4)

test_the_subject_name_cases_pass_compiled_part_1_of_4 if _differences_compiled("subject_name", _part("subject_name", 0, 4)) == set()

test_the_subject_name_cases_pass_compiled_part_2_of_4 if _differences_compiled("subject_name", _part("subject_name", 1, 4)) == set()

test_the_subject_name_cases_pass_compiled_part_3_of_4 if _differences_compiled("subject_name", _part("subject_name", 2, 4)) == set()

test_the_subject_name_cases_pass_compiled_part_4_of_4 if _differences_compiled("subject_name", _part("subject_name", 3, 4)) == set()

test_the_that_cases_pass if {
	_topic_failures("that") == _known_in("that")
	_compiled_differences("that") == set()
}

test_the_messages_cases_pass_part_1_of_4 if _part_passes("messages", 0, 4)

test_the_messages_cases_pass_compiled_part_1_of_4 if _differences_compiled("messages", _part("messages", 0, 4)) == set()

test_the_messages_cases_pass_part_2_of_4 if _part_passes("messages", 1, 4)

test_the_messages_cases_pass_compiled_part_2_of_4 if _differences_compiled("messages", _part("messages", 1, 4)) == set()

test_the_messages_cases_pass_part_3_of_4 if _part_passes("messages", 2, 4)

test_the_messages_cases_pass_compiled_part_3_of_4 if _differences_compiled("messages", _part("messages", 2, 4)) == set()

test_the_messages_cases_pass_part_4_of_4 if _part_passes("messages", 3, 4)

test_the_messages_cases_pass_compiled_part_4_of_4 if _differences_compiled("messages", _part("messages", 3, 4)) == set()

test_the_missing_cases_pass if {
	_topic_failures("missing") == _known_in("missing")
	_compiled_differences("missing") == set()
}

test_the_named_by_key_cases_pass if {
	_topic_failures("named_by_key") == _known_in("named_by_key")
	_compiled_differences("named_by_key") == set()
}

test_the_non_empty_string_cases_pass if {
	_topic_failures("non_empty_string") == _known_in("non_empty_string")
	_compiled_differences("non_empty_string") == set()
}

test_the_parts_cases_pass_part_1_of_3 if _part_passes("parts", 0, 3)

test_the_parts_cases_pass_part_2_of_3 if _part_passes("parts", 1, 3)

test_the_parts_cases_pass_part_3_of_3 if _part_passes("parts", 2, 3)

test_the_parts_cases_pass_compiled_part_1_of_3 if _differences_compiled("parts", _part("parts", 0, 3)) == set()

test_the_parts_cases_pass_compiled_part_2_of_3 if _differences_compiled("parts", _part("parts", 1, 3)) == set()

test_the_parts_cases_pass_compiled_part_3_of_3 if _differences_compiled("parts", _part("parts", 2, 3)) == set()

test_the_patterns_cases_pass if {
	_topic_failures("patterns") == _known_in("patterns")
	_compiled_differences("patterns") == set()
}

test_the_present_cases_pass if {
	_topic_failures("present") == _known_in("present")
	_compiled_differences("present") == set()
}

test_the_range_cases_pass if {
	_topic_failures("range") == _known_in("range")
	_compiled_differences("range") == set()
}

test_the_row_parts_cases_pass if {
	_topic_failures("row_parts") == _known_in("row_parts")
	_compiled_differences("row_parts") == set()
}

test_the_for_lookup_cases_pass if {
	_topic_failures("for_lookup") == _known_in("for_lookup")
	_compiled_differences("for_lookup") == set()
}

test_the_for_lookup_later_cases_pass if {
	_topic_failures("for_lookup_later") == _known_in("for_lookup_later")
	_compiled_differences("for_lookup_later") == set()
}

test_the_named_by_key_b_cases_pass if {
	_topic_failures("named_by_key_b") == _known_in("named_by_key_b")
	_compiled_differences("named_by_key_b") == set()
}

test_the_ids_cases_pass_part_1_of_4 if _dealt_part_passes("ids", 0, 4)

test_the_ids_cases_pass_part_2_of_4 if _dealt_part_passes("ids", 1, 4)

test_the_ids_cases_pass_part_3_of_4 if _dealt_part_passes("ids", 2, 4)

test_the_ids_cases_pass_part_4_of_4 if _dealt_part_passes("ids", 3, 4)

test_the_ids_cases_pass_compiled_part_1_of_4 if _differences_compiled("ids", _dealt_part("ids", 0, 4)) == set()

test_the_ids_cases_pass_compiled_part_2_of_4 if _differences_compiled("ids", _dealt_part("ids", 1, 4)) == set()

test_the_ids_cases_pass_compiled_part_3_of_4 if _differences_compiled("ids", _dealt_part("ids", 2, 4)) == set()

test_the_ids_cases_pass_compiled_part_4_of_4 if _differences_compiled("ids", _dealt_part("ids", 3, 4)) == set()

test_the_members_cases_pass if {
	_topic_failures("members") == _known_in("members")
	_compiled_differences("members") == set()
}

test_the_requirements_cases_pass if {
	_topic_failures("requirements") == _known_in("requirements")
	_compiled_differences("requirements") == set()
}

_part(topic, n, parts) := [group | some i, group in _topic_cases(topic); i % parts == n]

_case_part(topic, n, parts) := [object.union(group, {"cases": cases}) |
	some i, group in _topic_cases(topic)
	cases := [c | some j, c in group.cases; (i + j) % parts == n]
	count(cases) > 0
]

_case_part_passes(topic, n, parts) if _failures(topic, _case_part(topic, n, parts)) == known_differences & {concat(" / ", [topic, group.description, c.description]) |
	some group in _case_part(topic, n, parts)
	some c in group.cases
}

_dealt_part(topic, n, parts) := [object.union(group, {"cases": cases}) |
	groups := _topic_cases(topic)
	some i, group in groups
	before := sum([count(g.cases) | some g in array.slice(groups, 0, i)])
	cases := [c | some j, c in group.cases; (before + j) % parts == n]
	count(cases) > 0
]

_dealt_part_passes(topic, n, parts) if {
	groups := _dealt_part(topic, n, parts)
	_failures(topic, groups) == known_differences & {concat(" / ", [topic, group.description, c.description]) |
		some group in groups
		some c in group.cases
	}
}

_part_passes(topic, n, parts) if _failures(topic, _part(topic, n, parts)) == known_differences & {concat(" / ", [topic, group.description, c.description]) |
	some group in _part(topic, n, parts)
	some c in group.cases
}

test_the_sentences_cases_pass_part_1_of_8 if _part_passes("sentences", 0, 8)

test_the_sentences_cases_pass_part_2_of_8 if _part_passes("sentences", 1, 8)

test_the_sentences_cases_pass_part_3_of_8 if _part_passes("sentences", 2, 8)

test_the_sentences_cases_pass_part_4_of_8 if _part_passes("sentences", 3, 8)

test_the_sentences_cases_pass_part_5_of_8 if _part_passes("sentences", 4, 8)

test_the_sentences_cases_pass_part_6_of_8 if _part_passes("sentences", 5, 8)

test_the_sentences_cases_pass_part_7_of_8 if _part_passes("sentences", 6, 8)

test_the_sentences_cases_pass_part_8_of_8 if _part_passes("sentences", 7, 8)

test_the_sentences_cases_pass_compiled_part_1_of_8 if _differences_compiled("sentences", _part("sentences", 0, 8)) == set()

test_the_sentences_cases_pass_compiled_part_2_of_8 if _differences_compiled("sentences", _part("sentences", 1, 8)) == set()

test_the_sentences_cases_pass_compiled_part_3_of_8 if _differences_compiled("sentences", _part("sentences", 2, 8)) == set()

test_the_sentences_cases_pass_compiled_part_4_of_8 if _differences_compiled("sentences", _part("sentences", 3, 8)) == set()

test_the_sentences_cases_pass_compiled_part_5_of_8 if _differences_compiled("sentences", _part("sentences", 4, 8)) == set()

test_the_sentences_cases_pass_compiled_part_6_of_8 if _differences_compiled("sentences", _part("sentences", 5, 8)) == set()

test_the_sentences_cases_pass_compiled_part_7_of_8 if _differences_compiled("sentences", _part("sentences", 6, 8)) == set()

test_the_sentences_cases_pass_compiled_part_8_of_8 if _differences_compiled("sentences", _part("sentences", 7, 8)) == set()

test_the_subjects_cases_pass_part_1_of_6 if _part_passes("subjects", 0, 6)

test_the_subjects_cases_pass_part_2_of_6 if _part_passes("subjects", 1, 6)

test_the_subjects_cases_pass_part_3_of_6 if _part_passes("subjects", 2, 6)

test_the_subjects_cases_pass_part_4_of_6 if _part_passes("subjects", 3, 6)

test_the_subjects_cases_pass_part_5_of_6 if _part_passes("subjects", 4, 6)

test_the_subjects_cases_pass_part_6_of_6 if _part_passes("subjects", 5, 6)

test_the_subjects_cases_pass_compiled_part_1_of_6 if _differences_compiled("subjects", _part("subjects", 0, 6)) == set()

test_the_subjects_cases_pass_compiled_part_2_of_6 if _differences_compiled("subjects", _part("subjects", 1, 6)) == set()

test_the_subjects_cases_pass_compiled_part_3_of_6 if _differences_compiled("subjects", _part("subjects", 2, 6)) == set()

test_the_subjects_cases_pass_compiled_part_4_of_6 if _differences_compiled("subjects", _part("subjects", 3, 6)) == set()

test_the_subjects_cases_pass_compiled_part_5_of_6 if _differences_compiled("subjects", _part("subjects", 4, 6)) == set()

test_the_subjects_cases_pass_compiled_part_6_of_6 if _differences_compiled("subjects", _part("subjects", 5, 6)) == set()

test_the_derived_cases_pass_part_1_of_6 if _part_passes("derived", 0, 6)

test_the_derived_cases_pass_part_2_of_6 if _part_passes("derived", 1, 6)

test_the_derived_cases_pass_part_3_of_6 if _part_passes("derived", 2, 6)

test_the_derived_cases_pass_part_4_of_6 if _part_passes("derived", 3, 6)

test_the_derived_cases_pass_part_5_of_6 if _part_passes("derived", 4, 6)

test_the_derived_cases_pass_part_6_of_6 if _part_passes("derived", 5, 6)

test_the_derived_cases_pass_compiled_part_1_of_6 if _differences_compiled("derived", _part("derived", 0, 6)) == set()

test_the_derived_cases_pass_compiled_part_2_of_6 if _differences_compiled("derived", _part("derived", 1, 6)) == set()

test_the_derived_cases_pass_compiled_part_3_of_6 if _differences_compiled("derived", _part("derived", 2, 6)) == set()

test_the_derived_cases_pass_compiled_part_4_of_6 if _differences_compiled("derived", _part("derived", 3, 6)) == set()

test_the_derived_cases_pass_compiled_part_5_of_6 if _differences_compiled("derived", _part("derived", 4, 6)) == set()

test_the_derived_cases_pass_compiled_part_6_of_6 if _differences_compiled("derived", _part("derived", 5, 6)) == set()

test_the_for_cases_pass_part_1_of_24 if _dealt_part_passes("for", 0, 24)

test_the_for_cases_pass_part_2_of_24 if _dealt_part_passes("for", 1, 24)

test_the_for_cases_pass_part_3_of_24 if _dealt_part_passes("for", 2, 24)

test_the_for_cases_pass_part_4_of_24 if _dealt_part_passes("for", 3, 24)

test_the_for_cases_pass_part_5_of_24 if _dealt_part_passes("for", 4, 24)

test_the_for_cases_pass_part_6_of_24 if _dealt_part_passes("for", 5, 24)

test_the_for_cases_pass_part_7_of_24 if _dealt_part_passes("for", 6, 24)

test_the_for_cases_pass_part_8_of_24 if _dealt_part_passes("for", 7, 24)

test_the_for_cases_pass_part_9_of_24 if _dealt_part_passes("for", 8, 24)

test_the_for_cases_pass_part_10_of_24 if _dealt_part_passes("for", 9, 24)

test_the_for_cases_pass_part_11_of_24 if _dealt_part_passes("for", 10, 24)

test_the_for_cases_pass_part_12_of_24 if _dealt_part_passes("for", 11, 24)

test_the_for_cases_pass_part_13_of_24 if _dealt_part_passes("for", 12, 24)

test_the_for_cases_pass_part_14_of_24 if _dealt_part_passes("for", 13, 24)

test_the_for_cases_pass_part_15_of_24 if _dealt_part_passes("for", 14, 24)

test_the_for_cases_pass_part_16_of_24 if _dealt_part_passes("for", 15, 24)

test_the_for_cases_pass_part_17_of_24 if _dealt_part_passes("for", 16, 24)

test_the_for_cases_pass_part_18_of_24 if _dealt_part_passes("for", 17, 24)

test_the_for_cases_pass_part_19_of_24 if _dealt_part_passes("for", 18, 24)

test_the_for_cases_pass_part_20_of_24 if _dealt_part_passes("for", 19, 24)

test_the_for_cases_pass_part_21_of_24 if _dealt_part_passes("for", 20, 24)

test_the_for_cases_pass_part_22_of_24 if _dealt_part_passes("for", 21, 24)

test_the_for_cases_pass_part_23_of_24 if _dealt_part_passes("for", 22, 24)

test_the_for_cases_pass_part_24_of_24 if _dealt_part_passes("for", 23, 24)

test_the_for_cases_pass_compiled_part_1_of_40 if _differences_compiled("for", _dealt_part("for", 0, 40)) == set()

test_the_for_cases_pass_compiled_part_2_of_40 if _differences_compiled("for", _dealt_part("for", 1, 40)) == set()

test_the_for_cases_pass_compiled_part_3_of_40 if _differences_compiled("for", _dealt_part("for", 2, 40)) == set()

test_the_for_cases_pass_compiled_part_4_of_40 if _differences_compiled("for", _dealt_part("for", 3, 40)) == set()

test_the_for_cases_pass_compiled_part_5_of_40 if _differences_compiled("for", _dealt_part("for", 4, 40)) == set()

test_the_for_cases_pass_compiled_part_6_of_40 if _differences_compiled("for", _dealt_part("for", 5, 40)) == set()

test_the_for_cases_pass_compiled_part_7_of_40 if _differences_compiled("for", _dealt_part("for", 6, 40)) == set()

test_the_for_cases_pass_compiled_part_8_of_40 if _differences_compiled("for", _dealt_part("for", 7, 40)) == set()

test_the_for_cases_pass_compiled_part_9_of_40 if _differences_compiled("for", _dealt_part("for", 8, 40)) == set()

test_the_for_cases_pass_compiled_part_10_of_40 if _differences_compiled("for", _dealt_part("for", 9, 40)) == set()

test_the_for_cases_pass_compiled_part_11_of_40 if _differences_compiled("for", _dealt_part("for", 10, 40)) == set()

test_the_for_cases_pass_compiled_part_12_of_40 if _differences_compiled("for", _dealt_part("for", 11, 40)) == set()

test_the_for_cases_pass_compiled_part_13_of_40 if _differences_compiled("for", _dealt_part("for", 12, 40)) == set()

test_the_for_cases_pass_compiled_part_14_of_40 if _differences_compiled("for", _dealt_part("for", 13, 40)) == set()

test_the_for_cases_pass_compiled_part_15_of_40 if _differences_compiled("for", _dealt_part("for", 14, 40)) == set()

test_the_for_cases_pass_compiled_part_16_of_40 if _differences_compiled("for", _dealt_part("for", 15, 40)) == set()

test_the_for_cases_pass_compiled_part_17_of_40 if _differences_compiled("for", _dealt_part("for", 16, 40)) == set()

test_the_for_cases_pass_compiled_part_18_of_40 if _differences_compiled("for", _dealt_part("for", 17, 40)) == set()

test_the_for_cases_pass_compiled_part_19_of_40 if _differences_compiled("for", _dealt_part("for", 18, 40)) == set()

test_the_for_cases_pass_compiled_part_20_of_40 if _differences_compiled("for", _dealt_part("for", 19, 40)) == set()

test_the_for_cases_pass_compiled_part_21_of_40 if _differences_compiled("for", _dealt_part("for", 20, 40)) == set()

test_the_for_cases_pass_compiled_part_22_of_40 if _differences_compiled("for", _dealt_part("for", 21, 40)) == set()

test_the_for_cases_pass_compiled_part_23_of_40 if _differences_compiled("for", _dealt_part("for", 22, 40)) == set()

test_the_for_cases_pass_compiled_part_24_of_40 if _differences_compiled("for", _dealt_part("for", 23, 40)) == set()

test_the_for_cases_pass_compiled_part_25_of_40 if _differences_compiled("for", _dealt_part("for", 24, 40)) == set()

test_the_for_cases_pass_compiled_part_26_of_40 if _differences_compiled("for", _dealt_part("for", 25, 40)) == set()

test_the_for_cases_pass_compiled_part_27_of_40 if _differences_compiled("for", _dealt_part("for", 26, 40)) == set()

test_the_for_cases_pass_compiled_part_28_of_40 if _differences_compiled("for", _dealt_part("for", 27, 40)) == set()

test_the_for_cases_pass_compiled_part_29_of_40 if _differences_compiled("for", _dealt_part("for", 28, 40)) == set()

test_the_for_cases_pass_compiled_part_30_of_40 if _differences_compiled("for", _dealt_part("for", 29, 40)) == set()

test_the_for_cases_pass_compiled_part_31_of_40 if _differences_compiled("for", _dealt_part("for", 30, 40)) == set()

test_the_for_cases_pass_compiled_part_32_of_40 if _differences_compiled("for", _dealt_part("for", 31, 40)) == set()

test_the_for_cases_pass_compiled_part_33_of_40 if _differences_compiled("for", _dealt_part("for", 32, 40)) == set()

test_the_for_cases_pass_compiled_part_34_of_40 if _differences_compiled("for", _dealt_part("for", 33, 40)) == set()

test_the_for_cases_pass_compiled_part_35_of_40 if _differences_compiled("for", _dealt_part("for", 34, 40)) == set()

test_the_for_cases_pass_compiled_part_36_of_40 if _differences_compiled("for", _dealt_part("for", 35, 40)) == set()

test_the_for_cases_pass_compiled_part_37_of_40 if _differences_compiled("for", _dealt_part("for", 36, 40)) == set()

test_the_for_cases_pass_compiled_part_38_of_40 if _differences_compiled("for", _dealt_part("for", 37, 40)) == set()

test_the_for_cases_pass_compiled_part_39_of_40 if _differences_compiled("for", _dealt_part("for", 38, 40)) == set()

test_the_for_cases_pass_compiled_part_40_of_40 if _differences_compiled("for", _dealt_part("for", 39, 40)) == set()

test_the_walks_cases_pass_part_1_of_6 if _case_part_passes("walks", 0, 6)

test_the_walks_cases_pass_compiled_part_1_of_6 if _differences_compiled("walks", _case_part("walks", 0, 6)) == set()

test_the_walks_cases_pass_part_2_of_6 if _case_part_passes("walks", 1, 6)

test_the_walks_cases_pass_compiled_part_2_of_6 if _differences_compiled("walks", _case_part("walks", 1, 6)) == set()

test_the_walks_cases_pass_part_3_of_6 if _case_part_passes("walks", 2, 6)

test_the_walks_cases_pass_compiled_part_3_of_6 if _differences_compiled("walks", _case_part("walks", 2, 6)) == set()

test_the_walks_cases_pass_part_4_of_6 if _case_part_passes("walks", 3, 6)

test_the_walks_cases_pass_compiled_part_4_of_6 if _differences_compiled("walks", _case_part("walks", 3, 6)) == set()

test_the_walks_cases_pass_part_5_of_6 if _case_part_passes("walks", 4, 6)

test_the_walks_cases_pass_compiled_part_5_of_6 if _differences_compiled("walks", _case_part("walks", 4, 6)) == set()

test_the_walks_cases_pass_part_6_of_6 if _case_part_passes("walks", 5, 6)

test_the_walks_cases_pass_compiled_part_6_of_6 if _differences_compiled("walks", _case_part("walks", 5, 6)) == set()

test_a_case_with_the_wrong_rows_is_listed_by_name if {
	failures == {"topic / group / case"} with data.spec.cases as {"topic": [{
		"description": "group",
		"policy": {"ergo_spec": "{{spec}}", "subjects": {"subject": {"from": "$input", "identified_by": "x"}}, "requirements": {"s": {"subject": "subject", "checks": {"c": "x exists"}}}},
		"cases": [{"description": "case", "input": {"x": 1}, "results": []}],
	}]}
}

test_a_case_with_the_wrong_status_is_listed_by_name if {
	failures == {"topic / group / case"} with data.spec.cases as {"topic": [{
		"description": "group",
		"policy": {"ergo_spec": "{{spec}}", "subjects": {"subject": {"from": "$input"}}, "requirements": {"s": {"subject": "subject", "checks": {"c": "x exists"}}}},
		"cases": [{"description": "case", "input": {"x": 1}, "status": {"s": "not_met"}, "results": [{
			"requirement": "s", "subject": {"type": "subject", "id": {"x": 1}}, "check": "c",
			"passed": true, "cause": "satisfied", "inputs": [{"name": "x", "value": 1}],
		}]}],
	}]}
}

test_a_case_with_the_wrong_expression_is_listed_by_name if {
	failures == {"topic / group / case"} with data.spec.cases as {"topic": [{
		"description": "group",
		"policy": {"ergo_spec": "{{spec}}", "subjects": {"subject": {"from": "$input"}}, "requirements": {"s": {"subject": "subject", "checks": {"c": "x exists"}}}},
		"cases": [{"description": "case", "input": {"x": 1}, "expressions": {"s": {"c": "y is present"}}, "results": [{
			"requirement": "s", "subject": {"type": "subject", "id": {"x": 1}}, "check": "c",
			"passed": true, "cause": "satisfied", "inputs": [{"name": "x", "value": 1}],
		}]}],
	}]}
}

test_a_case_with_the_wrong_refs_is_listed_by_name if {
	failures == {"topic / group / case"} with data.spec.cases as {"topic": [{
		"description": "group",
		"policy": {"ergo_spec": "{{spec}}", "subjects": {"subject": {"from": "$input"}}, "requirements": {"s": {"subject": "subject", "checks": {"c": "x exists"}}}},
		"cases": [{"description": "case", "input": {"x": 1}, "refs": {"s": {"c": [{"name": "$$params.x", "value": 1}]}}, "results": [{
			"requirement": "s", "subject": {"type": "subject", "id": {"x": 1}}, "check": "c",
			"passed": true, "cause": "satisfied", "inputs": [{"name": "x", "value": 1}],
		}]}],
	}]}
}

test_a_case_with_the_wrong_requirement_entry_is_listed_by_name if {
	every want in [{"subjects": {"matching": 2, "total": 1}}, {"checks": {"$min_subjects": {"description": "nope"}}}] {
		failures == {"topic / group / case"} with data.spec.cases as {"topic": [{
			"description": "group",
			"policy": {"ergo_spec": "{{spec}}", "subjects": {"subject": {"from": "$input"}}, "requirements": {"s": {"subject": "subject", "checks": {"c": "x exists"}}}},
			"cases": [{"description": "case", "input": {"x": 1}, "requirements": {"s": want}, "results": [{
				"requirement": "s", "subject": {"type": "subject", "id": {"x": 1}}, "check": "c",
				"passed": true, "cause": "satisfied", "inputs": [{"name": "x", "value": 1}],
			}]}],
		}]}
	}
}

test_a_case_with_the_wrong_violations_is_listed_by_name if {
	failures == {"topic / group / case"} with data.spec.cases as {"topic": [{
		"description": "group",
		"policy": {"ergo_spec": "{{spec}}", "subjects": {"subject": {"from": "$input"}}, "requirements": {"s": {"subject": "subject", "checks": {"c": "x exists"}}}},
		"cases": [{"description": "case", "input": {"x": 1}, "violations": [{}], "results": [{
			"requirement": "s", "subject": {"type": "subject", "id": {"x": 1}}, "check": "c",
			"passed": true, "cause": "satisfied", "inputs": [{"name": "x", "value": 1}],
		}]}],
	}]}
}

test_a_case_with_the_wrong_compliant_is_listed_by_name if {
	failures == {"topic / group / case"} with data.spec.cases as {"topic": [{
		"description": "group",
		"policy": {"ergo_spec": "{{spec}}", "subjects": {"subject": {"from": "$input"}}, "requirements": {"s": {"subject": "subject", "checks": {"c": "x exists"}}}},
		"cases": [{"description": "case", "input": {"x": 1}, "compliant": false, "results": [{
			"requirement": "s", "subject": {"type": "subject", "id": {"x": 1}}, "check": "c",
			"passed": true, "cause": "satisfied", "inputs": [{"name": "x", "value": 1}],
		}]}],
	}]}
}

test_a_case_with_the_wrong_report_field_is_listed_by_name if {
	failures == {"topic / group / case"} with data.spec.cases as {"topic": [{
		"description": "group",
		"policy": {"ergo_spec": "{{spec}}", "subjects": {"subject": {"from": "$input"}}, "requirements": {"s": {"subject": "subject", "checks": {"c": "x exists"}}}},
		"cases": [{"description": "case", "input": {"x": 1}, "report": {"description": "nope"}, "results": [{
			"requirement": "s", "subject": {"type": "subject", "id": {"x": 1}}, "check": "c",
			"passed": true, "cause": "satisfied", "inputs": [{"name": "x", "value": 1}],
		}]}],
	}]}
}

_passes(group, c) if {
	report := _report(group, c)
	[r | some r in report.results; _compared(r.check, c)] == c.results
	every name, status in object.get(c, "status", {}) {
		report.requirements[name].status == status
	}
	object.get(c, "compliant", report.compliant) == report.compliant
	every name, checks in object.get(c, "expressions", {}) {
		every check, expression in checks {
			report.requirements[name].checks[check].expression == expression
		}
	}
	every name, want in object.get(c, "requirements", {}) {
		every field, value in want {
			_field_matches(report.requirements[name], field, value)
		}
	}
	_violations_match(c, report)
	every field, value in object.get(c, "report", {}) {
		report[field] == value
	}
	every name, checks in object.get(c, "refs", {}) {
		every check, refs in checks {
			object.get(report.requirements[name].checks[check], "$refs", []) == refs
		}
	}
}

_violations_match(c, _) if not "violations" in object.keys(c)

_violations_match(c, report) if c.violations == ergo.violations(report)

_field_matches(entry, "checks", value) if {
	every check, fields in value {
		every field, value in fields {
			entry.checks[check][field] == value
		}
	}
}

_field_matches(entry, field, value) if {
	field != "checks"
	entry[field] == value
}

_report(group, c) := ergo.report(c.input, group.policy, group.params) if "params" in object.keys(group)

_report(group, c) := ergo.report(c.input, group.policy, {}) if not "params" in object.keys(group)

_compared(check, _) if not startswith(check, "$")

_compared("$applies", _)

_compared(check, c) if {
	some r in c.results
	r.check == check
}

test_a_known_difference_that_passes_fails_its_folder if {
	cases := {"topic": [{
		"description": "group",
		"policy": {"ergo_spec": "{{spec}}", "subjects": {"subject": {"from": "$input", "identified_by": "x"}}, "requirements": {"s": {"subject": "subject", "checks": {"c": "x exists"}}}},
		"cases": [{"description": "case", "input": {"x": 1}, "results": [{
			"requirement": "s", "subject": {"type": "subject", "id": 1}, "check": "c",
			"passed": true, "cause": "satisfied", "inputs": [{"name": "x", "value": 1, "locations": ["/x"]}],
		}]}],
	}]}
	_topic_failures("topic") == set() with data.spec.cases as cases
	_known_in("topic") == {"topic / group / case"} with data.spec.cases as cases with known_differences as {"topic / group / case", "other / g / c"}
}

_wrapped_compile(policy) := {"wrapped": policy}

test_a_case_whose_compiled_policy_gives_another_report_is_listed_by_name if {
	_compiled_differences("topic") == {"topic / group / case"} with data.spec.cases as {"topic": [{
		"description": "group",
		"policy": {"ergo_spec": "{{spec}}", "subjects": {"subject": {"from": "$input"}}, "requirements": {"s": {"subject": "subject", "checks": {"c": "x exists"}}}},
		"cases": [{"description": "case", "input": {"x": 1}, "results": []}],
	}]}
		with data.ergo.compile as _wrapped_compile
}

test_a_dealt_part_takes_the_cases_of_every_group_in_turn if {
	cases := {"topic": [
		{"description": "a", "cases": [{"description": "1"}, {"description": "2"}, {"description": "3"}]},
		{"description": "b", "cases": [{"description": "4"}]},
		{"description": "c", "cases": [{"description": "5"}, {"description": "6"}]},
	]}
	dealt := [[concat("/", [group.description, c.description]) | some group in _dealt_part("topic", n, 4); some c in group.cases] | some n in numbers.range(0, 3)] with data.spec.cases as cases
	dealt == [["a/1", "c/5"], ["a/2", "c/6"], ["a/3"], ["b/4"]]
	[count(_dealt_part("topic", n, 4)) | some n in numbers.range(0, 3)] == [2, 2, 1, 1] with data.spec.cases as cases
}

test_the_spec_placeholder_is_filled_whole_and_inside_text if {
	cases := {"topic": [{"policy": {"ergo_spec": "{{spec}}"}, "cases": [{"results": [{"message": "expected {{spec}} here"}]}]}]}
	filled := _topic_cases("topic") with data.spec.cases as cases
	filled[0].policy.ergo_spec == ergo._spec
	filled[0].cases[0].results[0].message == concat("", ["expected ", ergo._spec, " here"])
}

test_a_case_that_writes_another_version_is_still_rejected if {
	failures == {"topic / group / case"} with data.spec.cases as {"topic": [{
		"description": "group",
		"policy": {"ergo_spec": "v0.5", "subjects": {"subject": {"from": "$input"}}, "requirements": {"s": {"subject": "subject", "checks": {"c": "x exists"}}}},
		"cases": [{"description": "case", "input": {"x": 1}, "results": [{
			"requirement": "s", "subject": {"type": "subject", "id": 1}, "check": "c",
			"passed": true, "cause": "satisfied", "inputs": [{"name": "x", "value": 1, "locations": ["/x"]}],
		}]}],
	}]}
}

test_a_case_with_the_shown_mark_is_read_as_one_without if {
	failures == set() with data.spec.cases as {"topic": [{
		"description": "group",
		"policy": {"ergo_spec": "{{spec}}", "subjects": {"subject": {"from": "$input", "identified_by": "x"}}, "requirements": {"s": {"subject": "subject", "checks": {"c": "x exists"}}}},
		"cases": [{"description": "case", "shown": ["path.start"], "input": {"x": 1}, "results": [{
			"requirement": "s", "subject": {"type": "subject", "id": 1}, "check": "c",
			"passed": true, "cause": "satisfied", "inputs": [{"name": "x", "value": 1, "locations": ["/x"]}],
		}]}],
	}]}
}
