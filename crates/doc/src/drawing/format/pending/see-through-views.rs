//! A saved view may set `see_through` (true or false) in its settings: whether a body drawn less than
//! fully opaque lets the lines behind it show. Written only when a view sets it; an older drawing
//! has none, and its views draw as before (off). The last release warns about the newer format
//! number and reads the view without the setting, so its views draw every body as opaque.
