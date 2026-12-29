/* Rust's bundled ASan runtime carries DWARF 5 and is linked first, so a binary's first compile unit would be
 * DWARF 5 (Mayhem's triage reads DWARF < 4 only). This unit is linked before it, with DWARF 3. */
int bee_mayhem_dwarf3_marker(void) { return 0; }
