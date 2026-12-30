package ergo_test

import data.ergo
import rego.v1

test_key_steps_that_are_names_are_not_read_as_indexes if {
	ergo._s_leaf_step_text("name") == ".name"
	ergo._s_leaf_step_text({"index": 1}) == "[1]"
	ergo._s_key_lifted({"start": "params", "steps": ["name"]}) == {"start": "params", "steps": ["name"]}
}

test_an_id_is_a_path_inside_each_subject_so_it_cannot_start_at_the_input_or_the_params if {
	every text in ["$input.x", "$input", "$params.x"] {
		ergo._s_id_read(text) == {"problems": [`identified_by is a path, like "id" or "build.number", or "its location", "its position" or "its value"`]}
	}
	ergo._s_id_read("meta.id") == {"path": ["meta", "id"]}
}

test_an_id_key_of_any_length_that_starts_at_neither_params_nor_input_is_not_a_path if {
	every text in ["meta named by name", "meta named by kind.a", "meta named by kind.a.b", "meta named by kind.a.b.c", "x.meta named by kind.a.b", "meta named by kind.a[0]", "meta named by pr.a.b", "meta named by first of kind.a", "meta[kind.a.b]"] {
		ergo._s_id_read(text) == {"problems": [`identified_by is a path, like "id" or "build.number", or "its location", "its position" or "its value"`]}
	}
	ergo._s_id_read("meta named by $params.g.x") == {"path": ["meta", {"ref": ["$$params", "g", "x"]}]}
}

test_an_id_field_named_by_a_param_reads_each_subjects_field if {
	ergo._s_id_read("field named by $params.g") == {"path": [{"ref": ["$$params", "g"]}]}
	ergo._s_id_read("field named by $input.k") == {"path": [{"ref": ["$$input", "k"]}]}
}

test_an_id_with_field_named_by_a_key_from_neither_params_nor_input_or_more_than_a_path_is_not_a_path if {
	every text in ["field named by name", "field named by kind.a", "field named by kind.a.b", "every field named by $params.f", "field named by $params.f whose x is 1"] {
		ergo._s_id_read(text) == {"problems": [`identified_by is a path, like "id" or "build.number", or "its location", "its position" or "its value"`]}
	}
}

test_its_location_its_position_and_its_value_are_forms_and_quoted_they_are_paths if {
	ergo._s_id_read("its location") == {"form": "location"}
	ergo._s_id_read("its position") == {"form": "position"}
	ergo._s_id_read("its value") == {"form": "value"}
	ergo._s_id_read(" its   position\n") == {"form": "position"}
	ergo._s_id_read(`"its position"`) == {"path": ["its position"]}
	ergo._s_id_read(`"its value"`) == {"path": ["its value"]}
	ergo._s_id_read("its") == {"path": ["its"]}
	ergo._s_id_read("its.value") == {"path": ["its", "value"]}
}

test_a_compiled_form_is_written_back_as_its_words if {
	every form in ["location", "position", "value"] {
		ergo._c_id({"identified_by": {"form": form}}) == {"identified_by": concat(" ", ["its", form])}
	}
	ergo._c_id({"identified_by": ["its position"]}) == {"identified_by": `"its position"`}
}

test_a_near_miss_of_a_form_names_the_three_forms if {
	every text in ["its order", "its  value is", "its\tvalue", "it's value"] {
		ergo._s_id_read(text) == {"problems": [`identified_by is a path, like "id" or "build.number", or "its location", "its position" or "its value"`]}
	}
}

test_a_named_by_ref_prints_as_written_whatever_name_it_starts_with if {
	ergo._s_ref_text({"start": "params", "steps": ["k"]}) == "$params.k"
	ergo._s_ref_text({"start": "$Z", "steps": ["y"]}) == "$Z.y"
	ergo._s_ref_text({"start": "$G", "steps": []}) == "$G"
	ergo._for_line(`last of xs sorted by m[$G][sha] named by $Z.y ignoring case as c`).problems[0] == `"sorted by" can't take "ignoring case": to put text in order, write "sorted by m named by $G named by sha named by $Z.y alphabetically ignoring case"`
}

test_a_position_at_the_end_of_a_key_prints_in_words_inside_the_key if {
	_printed("x named by k[0] is 1") == "x named by item 1 of k is 1"
	_printed("x named by $params.k[2] is 1") == "x named by item 3 of $params.k is 1"
	_printed("x named by item 1 of k is 1") == "x named by item 1 of k is 1"
	_printed("x named by first of $params.k.v is 1") == "x named by item 1 of $params.k.v is 1"
}
