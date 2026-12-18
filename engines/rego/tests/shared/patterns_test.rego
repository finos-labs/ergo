package ergo_test

import data.ergo
import rego.v1

test_a_unicode_name_the_re2_syntax_page_does_not_list_makes_a_pattern_invalid if {
	every p in [`\p{^Greek}`, `\P{^Greek}`, `\p{greek}`, `\p{Letter}`, `\p{Any}`, `\p{ASCII}`, `\p{Cn}`, `\p{LC}`, `\p{Kirat_Rai}`, `\p{Tolong_Siki}`, `\pl`, `[\p{^Greek}]`, `a\p{Greek}\p{greek}`, `\\\p{greek}`] {
		not ergo._re2_pattern(p)
	}
}

test_every_unicode_name_the_re2_syntax_page_lists_is_listed if {
	count(ergo._re2_unicode_names) == 199
	every n in ergo._re2_unicode_names {
		not ergo._unlisted_unicode_name(concat("", [`\p{`, n, "}"]))
		not ergo._unlisted_unicode_name(concat("", [`[^\P{`, n, "}]"]))
	}
	every n in ["C", "L", "M", "N", "P", "S", "Z"] {
		not ergo._unlisted_unicode_name(concat("", [`\p`, n]))
	}
}

test_a_unicode_name_the_re2_syntax_page_lists_is_valid if {
	every p in [`\pL`, `\p{Lu}`, `\p{Cs}`, `\P{Co}`, `\p{Greek}`, `\p{Latin}`, `\p{Han}`, `[\p{Common}\p{Inherited}]`] {
		ergo._re2_pattern(p)
	}
}

test_a_unicode_name_in_quoted_text_or_after_an_escaped_backslash_is_text if {
	every p in [`\Q\p{greek}\E`, `\Q\p{^Greek}`, `\\p{greek}`, `[\\p{Any}]`] {
		ergo._re2_pattern(p)
	}
}

test_a_pattern_re2_reads_is_valid if {
	every p in [`\pL`, `\PN`, `\p{Cs}`, `\101`, `[a-z&&b]`, `[[a-c]&&[b-d]]`, `\x{D800}`, `(?P<1a>x)`, `(?ii)a`, `a{01}`, `\<a`, ""] {
		ergo._re2_pattern(p)
	}
}

test_a_pattern_that_is_not_text_or_that_re2_rejects_is_not_valid if {
	every p in [1, null, ["a"], "(", `\u{41}`, `\p{Emoji}`, `\p{IsGreek}`, `\p{sc=Greek}`, `\C`, "a**", "{2}"] {
		not ergo._re2_pattern(p)
	}
}

test_a_single_byte_escape_makes_a_pattern_invalid_even_where_re2_reads_it if {
	every p in [`\C`, `a\C`, `[\C]`, `\Q\E\C`, `\\\C`] {
		ergo._single_byte(p)
	}
	every p in [`\\C`, `\QC\E`, `\Q\C\E`, `\Q\C`, `C`, `\pC`, `\p{C}`, `[\\C]`] {
		not ergo._single_byte(p)
	}
}
