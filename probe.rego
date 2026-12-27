package probe
read("check", text) := data.ergo._sentence(text)
read("for-line", text) := data.ergo._for_line(text)
read("from-line", text) := data.ergo._from_line(text)
out := [[{"kind": kind, "problems": object.get(read(kind, item.text), "problems", [])} | some kind in item.kinds] | some item in input.rows]
