//! A drawing can give its dimensions a second length unit (`alternate_length`:
//! `{"unit": "mm", "decimals": 3, "show_unit": false}`), so each length reads again in brackets
//! after the drawing's own, `34.055 [865.000]`. Written only when chosen. An older drawing has none
//! and reads as it did: one unit. The last release warns about the newer format number, opens what
//! it can read and keeps the rest.
