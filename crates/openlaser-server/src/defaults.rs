// SPDX-License-Identifier: GPL-3.0-or-later

//! Bundled metal recipes with original XML bytes and OpenLaser material artwork.

/// The supplied clean metal library; nozzle variants remain separate.
pub const METALS: &[(&str, &[u8])] = &[
    (
        "Aluminum - 1mm - AIR - 2.0S.xml",
        include_bytes!("../defaults/metal/Aluminum - 1mm - AIR - 2.0S.xml"),
    ),
    (
        "Aluminum - 1mm - N2 - 2.0S.xml",
        include_bytes!("../defaults/metal/Aluminum - 1mm - N2 - 2.0S.xml"),
    ),
    (
        "Aluminum - 2mm - AIR - 2.0S.xml",
        include_bytes!("../defaults/metal/Aluminum - 2mm - AIR - 2.0S.xml"),
    ),
    (
        "Aluminum - 2mm - N2 - 2.0S.xml",
        include_bytes!("../defaults/metal/Aluminum - 2mm - N2 - 2.0S.xml"),
    ),
    (
        "Aluminum - 3mm - AIR - 2.0S.xml",
        include_bytes!("../defaults/metal/Aluminum - 3mm - AIR - 2.0S.xml"),
    ),
    (
        "Aluminum - 3mm - N2 - 2.0S.xml",
        include_bytes!("../defaults/metal/Aluminum - 3mm - N2 - 2.0S.xml"),
    ),
    (
        "Aluminum - 4mm - AIR - 2.0S.xml",
        include_bytes!("../defaults/metal/Aluminum - 4mm - AIR - 2.0S.xml"),
    ),
    (
        "Aluminum - 4mm - N2 - 2.0S.xml",
        include_bytes!("../defaults/metal/Aluminum - 4mm - N2 - 2.0S.xml"),
    ),
    (
        "Aluminum - 5mm - AIR - 2.0S.xml",
        include_bytes!("../defaults/metal/Aluminum - 5mm - AIR - 2.0S.xml"),
    ),
    (
        "Aluminum - 6mm - AIR - 2.0S.xml",
        include_bytes!("../defaults/metal/Aluminum - 6mm - AIR - 2.0S.xml"),
    ),
    (
        "Brass - 1mm - AIR - 2.0S.xml",
        include_bytes!("../defaults/metal/Brass - 1mm - AIR - 2.0S.xml"),
    ),
    (
        "Brass - 1mm - N2 - 2.0S.xml",
        include_bytes!("../defaults/metal/Brass - 1mm - N2 - 2.0S.xml"),
    ),
    (
        "Brass - 2mm - AIR - 2.0S.xml",
        include_bytes!("../defaults/metal/Brass - 2mm - AIR - 2.0S.xml"),
    ),
    (
        "Brass - 2mm - N2 - 2.0S.xml",
        include_bytes!("../defaults/metal/Brass - 2mm - N2 - 2.0S.xml"),
    ),
    (
        "Brass - 3mm - AIR - 2.0S.xml",
        include_bytes!("../defaults/metal/Brass - 3mm - AIR - 2.0S.xml"),
    ),
    (
        "Brass - 3mm - N2 - 2.0S.xml",
        include_bytes!("../defaults/metal/Brass - 3mm - N2 - 2.0S.xml"),
    ),
    (
        "Carbon Steel - 10mm - O2 - 4.0D.xml",
        include_bytes!("../defaults/metal/Carbon Steel - 10mm - O2 - 4.0D.xml"),
    ),
    (
        "Carbon Steel - 1mm - AIR - 2.0S.xml",
        include_bytes!("../defaults/metal/Carbon Steel - 1mm - AIR - 2.0S.xml"),
    ),
    (
        "Carbon Steel - 2mm - AIR - 2.0S.xml",
        include_bytes!("../defaults/metal/Carbon Steel - 2mm - AIR - 2.0S.xml"),
    ),
    (
        "Carbon Steel - 3mm - AIR - 2.0S.xml",
        include_bytes!("../defaults/metal/Carbon Steel - 3mm - AIR - 2.0S.xml"),
    ),
    (
        "Carbon Steel - 3mm - O2 - 1.2D.xml",
        include_bytes!("../defaults/metal/Carbon Steel - 3mm - O2 - 1.2D.xml"),
    ),
    (
        "Carbon Steel - 4mm - AIR - 2.0S.xml",
        include_bytes!("../defaults/metal/Carbon Steel - 4mm - AIR - 2.0S.xml"),
    ),
    (
        "Carbon Steel - 4mm - O2 - 1.5D.xml",
        include_bytes!("../defaults/metal/Carbon Steel - 4mm - O2 - 1.5D.xml"),
    ),
    (
        "Carbon Steel - 5mm - AIR - 2.0S.xml",
        include_bytes!("../defaults/metal/Carbon Steel - 5mm - AIR - 2.0S.xml"),
    ),
    (
        "Carbon Steel - 5mm - O2 - 1.5D.xml",
        include_bytes!("../defaults/metal/Carbon Steel - 5mm - O2 - 1.5D.xml"),
    ),
    (
        "Carbon Steel - 6mm - AIR - 2.0S.xml",
        include_bytes!("../defaults/metal/Carbon Steel - 6mm - AIR - 2.0S.xml"),
    ),
    (
        "Carbon Steel - 6mm - O2 - 1.5D.xml",
        include_bytes!("../defaults/metal/Carbon Steel - 6mm - O2 - 1.5D.xml"),
    ),
    (
        "Carbon Steel - 7mm - O2 - 2.0D.xml",
        include_bytes!("../defaults/metal/Carbon Steel - 7mm - O2 - 2.0D.xml"),
    ),
    (
        "Carbon Steel - 8mm - O2 - 2.0D.xml",
        include_bytes!("../defaults/metal/Carbon Steel - 8mm - O2 - 2.0D.xml"),
    ),
    (
        "Galvanized Steel - 1mm - AIR - 2.0S.xml",
        include_bytes!("../defaults/metal/Galvanized Steel - 1mm - AIR - 2.0S.xml"),
    ),
    (
        "Galvanized Steel - 2mm - AIR - 2.0S.xml",
        include_bytes!("../defaults/metal/Galvanized Steel - 2mm - AIR - 2.0S.xml"),
    ),
    (
        "Galvanized Steel - 3mm - AIR - 2.0S.xml",
        include_bytes!("../defaults/metal/Galvanized Steel - 3mm - AIR - 2.0S.xml"),
    ),
    (
        "Galvanized Steel - 4mm - AIR - 2.0S.xml",
        include_bytes!("../defaults/metal/Galvanized Steel - 4mm - AIR - 2.0S.xml"),
    ),
    (
        "Galvanized Steel - 5mm - AIR - 2.0S.xml",
        include_bytes!("../defaults/metal/Galvanized Steel - 5mm - AIR - 2.0S.xml"),
    ),
    (
        "Stainless Steel - 1mm - AIR - 2.0S.xml",
        include_bytes!("../defaults/metal/Stainless Steel - 1mm - AIR - 2.0S.xml"),
    ),
    (
        "Stainless Steel - 1mm - N2 - 1.5S.xml",
        include_bytes!("../defaults/metal/Stainless Steel - 1mm - N2 - 1.5S.xml"),
    ),
    (
        "Stainless Steel - 1mm - N2 - 2.0S.xml",
        include_bytes!("../defaults/metal/Stainless Steel - 1mm - N2 - 2.0S.xml"),
    ),
    (
        "Stainless Steel - 2mm - AIR - 2.0S.xml",
        include_bytes!("../defaults/metal/Stainless Steel - 2mm - AIR - 2.0S.xml"),
    ),
    (
        "Stainless Steel - 2mm - N2 - 1.5S.xml",
        include_bytes!("../defaults/metal/Stainless Steel - 2mm - N2 - 1.5S.xml"),
    ),
    (
        "Stainless Steel - 2mm - N2 - 2.0S.xml",
        include_bytes!("../defaults/metal/Stainless Steel - 2mm - N2 - 2.0S.xml"),
    ),
    (
        "Stainless Steel - 3mm - AIR - 2.0S.xml",
        include_bytes!("../defaults/metal/Stainless Steel - 3mm - AIR - 2.0S.xml"),
    ),
    (
        "Stainless Steel - 3mm - N2 - 1.5S.xml",
        include_bytes!("../defaults/metal/Stainless Steel - 3mm - N2 - 1.5S.xml"),
    ),
    (
        "Stainless Steel - 3mm - N2 - 2.0S.xml",
        include_bytes!("../defaults/metal/Stainless Steel - 3mm - N2 - 2.0S.xml"),
    ),
    (
        "Stainless Steel - 4mm - AIR - 2.0S.xml",
        include_bytes!("../defaults/metal/Stainless Steel - 4mm - AIR - 2.0S.xml"),
    ),
    (
        "Stainless Steel - 4mm - N2 - 1.5S.xml",
        include_bytes!("../defaults/metal/Stainless Steel - 4mm - N2 - 1.5S.xml"),
    ),
    (
        "Stainless Steel - 4mm - N2 - 2.0S.xml",
        include_bytes!("../defaults/metal/Stainless Steel - 4mm - N2 - 2.0S.xml"),
    ),
    (
        "Stainless Steel - 5mm - AIR - 2.0S.xml",
        include_bytes!("../defaults/metal/Stainless Steel - 5mm - AIR - 2.0S.xml"),
    ),
    (
        "Stainless Steel - 5mm - N2 - 1.5S.xml",
        include_bytes!("../defaults/metal/Stainless Steel - 5mm - N2 - 1.5S.xml"),
    ),
    (
        "Stainless Steel - 5mm - N2 - 2.0D.xml",
        include_bytes!("../defaults/metal/Stainless Steel - 5mm - N2 - 2.0D.xml"),
    ),
    (
        "Stainless Steel - 6mm - AIR - 2.0S.xml",
        include_bytes!("../defaults/metal/Stainless Steel - 6mm - AIR - 2.0S.xml"),
    ),
];

/// Existing CO2 starter recipe.
pub const CO2: (&str, &[u8]) =
    ("Basswood-3MM_CO2 CUTTING.xml", include_bytes!("../defaults/Basswood-3MM_CO2 CUTTING.xml"));

/// The cutting parameters the vendor supplied on the USB stick with this
/// machine, beside the library above. `defaults/machine/SOURCES.json` maps each
/// file to its place on the stick; the bytes are unchanged.
pub const MACHINE: &[(&str, &[u8])] = &[
    (
        "Acrylic - 10mm - AIR - Machine.xml",
        include_bytes!("../defaults/machine/Acrylic - 10mm - AIR - Machine.xml"),
    ),
    (
        "Acrylic - 18mm - AIR - Machine.xml",
        include_bytes!("../defaults/machine/Acrylic - 18mm - AIR - Machine.xml"),
    ),
    (
        "Acrylic - 20mm - AIR - Machine.xml",
        include_bytes!("../defaults/machine/Acrylic - 20mm - AIR - Machine.xml"),
    ),
    (
        "Acrylic - 24mm - AIR - Machine.xml",
        include_bytes!("../defaults/machine/Acrylic - 24mm - AIR - Machine.xml"),
    ),
    (
        "Acrylic - 3mm - AIR - Machine.xml",
        include_bytes!("../defaults/machine/Acrylic - 3mm - AIR - Machine.xml"),
    ),
    (
        "Acrylic - 5mm - AIR - Machine.xml",
        include_bytes!("../defaults/machine/Acrylic - 5mm - AIR - Machine.xml"),
    ),
    (
        "Acrylic - 8mm - AIR - Machine.xml",
        include_bytes!("../defaults/machine/Acrylic - 8mm - AIR - Machine.xml"),
    ),
    (
        "Aluminum - 1mm - AIR - 1.5S - Machine.xml",
        include_bytes!("../defaults/machine/Aluminum - 1mm - AIR - 1.5S - Machine.xml"),
    ),
    (
        "Aluminum - 1mm - N2 - 1.5S - Machine.xml",
        include_bytes!("../defaults/machine/Aluminum - 1mm - N2 - 1.5S - Machine.xml"),
    ),
    (
        "Aluminum - 2mm - AIR - 1.5S - Machine.xml",
        include_bytes!("../defaults/machine/Aluminum - 2mm - AIR - 1.5S - Machine.xml"),
    ),
    (
        "Aluminum - 2mm - N2 - 1.5S - Machine.xml",
        include_bytes!("../defaults/machine/Aluminum - 2mm - N2 - 1.5S - Machine.xml"),
    ),
    (
        "Aluminum - 3mm - AIR - 1.5S - Machine.xml",
        include_bytes!("../defaults/machine/Aluminum - 3mm - AIR - 1.5S - Machine.xml"),
    ),
    (
        "Aluminum - 3mm - N2 - 1.5S - Machine.xml",
        include_bytes!("../defaults/machine/Aluminum - 3mm - N2 - 1.5S - Machine.xml"),
    ),
    (
        "Aluminum - 4mm - AIR - 1.5S - Machine.xml",
        include_bytes!("../defaults/machine/Aluminum - 4mm - AIR - 1.5S - Machine.xml"),
    ),
    (
        "Aluminum - 5mm - AIR - 1.5S - Machine.xml",
        include_bytes!("../defaults/machine/Aluminum - 5mm - AIR - 1.5S - Machine.xml"),
    ),
    (
        "Brass - 1mm - AIR - 1.5S - Machine.xml",
        include_bytes!("../defaults/machine/Brass - 1mm - AIR - 1.5S - Machine.xml"),
    ),
    (
        "Brass - 1mm - N2 - 1.5S - Machine.xml",
        include_bytes!("../defaults/machine/Brass - 1mm - N2 - 1.5S - Machine.xml"),
    ),
    (
        "Brass - 2mm - AIR - 1.5S - Machine.xml",
        include_bytes!("../defaults/machine/Brass - 2mm - AIR - 1.5S - Machine.xml"),
    ),
    (
        "Brass - 2mm - N2 - 1.5S - Machine.xml",
        include_bytes!("../defaults/machine/Brass - 2mm - N2 - 1.5S - Machine.xml"),
    ),
    (
        "Brass - 3mm - AIR - 1.5S - Machine.xml",
        include_bytes!("../defaults/machine/Brass - 3mm - AIR - 1.5S - Machine.xml"),
    ),
    (
        "Brass - 3mm - N2 - 1.5S - Machine.xml",
        include_bytes!("../defaults/machine/Brass - 3mm - N2 - 1.5S - Machine.xml"),
    ),
    (
        "Carbon Steel - 10mm - O2 - 4.0D - Machine.xml",
        include_bytes!("../defaults/machine/Carbon Steel - 10mm - O2 - 4.0D - Machine.xml"),
    ),
    (
        "Carbon Steel - 1mm - AIR - 1.5S - Machine.xml",
        include_bytes!("../defaults/machine/Carbon Steel - 1mm - AIR - 1.5S - Machine.xml"),
    ),
    (
        "Carbon Steel - 1mm - N2 - 1.5S - Machine.xml",
        include_bytes!("../defaults/machine/Carbon Steel - 1mm - N2 - 1.5S - Machine.xml"),
    ),
    (
        "Carbon Steel - 2mm - AIR - 1.5S - Machine.xml",
        include_bytes!("../defaults/machine/Carbon Steel - 2mm - AIR - 1.5S - Machine.xml"),
    ),
    (
        "Carbon Steel - 2mm - N2 - 1.5S - Machine.xml",
        include_bytes!("../defaults/machine/Carbon Steel - 2mm - N2 - 1.5S - Machine.xml"),
    ),
    (
        "Carbon Steel - 3mm - AIR - 1.5S - Machine.xml",
        include_bytes!("../defaults/machine/Carbon Steel - 3mm - AIR - 1.5S - Machine.xml"),
    ),
    (
        "Carbon Steel - 3mm - O2 - 1.2D - Machine.xml",
        include_bytes!("../defaults/machine/Carbon Steel - 3mm - O2 - 1.2D - Machine.xml"),
    ),
    (
        "Carbon Steel - 4mm - AIR - 1.5S - Machine.xml",
        include_bytes!("../defaults/machine/Carbon Steel - 4mm - AIR - 1.5S - Machine.xml"),
    ),
    (
        "Carbon Steel - 4mm - O2 - 1.2D - Machine.xml",
        include_bytes!("../defaults/machine/Carbon Steel - 4mm - O2 - 1.2D - Machine.xml"),
    ),
    (
        "Carbon Steel - 5mm - AIR - 1.5S - Machine.xml",
        include_bytes!("../defaults/machine/Carbon Steel - 5mm - AIR - 1.5S - Machine.xml"),
    ),
    (
        "Carbon Steel - 5mm - O2 - 1.2D - Machine.xml",
        include_bytes!("../defaults/machine/Carbon Steel - 5mm - O2 - 1.2D - Machine.xml"),
    ),
    (
        "Carbon Steel - 6mm - AIR - 1.5S - Machine.xml",
        include_bytes!("../defaults/machine/Carbon Steel - 6mm - AIR - 1.5S - Machine.xml"),
    ),
    (
        "Carbon Steel - 6mm - O2 - 4.0D - Machine.xml",
        include_bytes!("../defaults/machine/Carbon Steel - 6mm - O2 - 4.0D - Machine.xml"),
    ),
    (
        "Carbon Steel - 8mm - O2 - 4.0D - Machine.xml",
        include_bytes!("../defaults/machine/Carbon Steel - 8mm - O2 - 4.0D - Machine.xml"),
    ),
    (
        "MDF - 3mm - AIR - Machine.xml",
        include_bytes!("../defaults/machine/MDF - 3mm - AIR - Machine.xml"),
    ),
    (
        "MDF - 6mm - AIR - Machine.xml",
        include_bytes!("../defaults/machine/MDF - 6mm - AIR - Machine.xml"),
    ),
    (
        "MDF - 9mm - AIR - Machine.xml",
        include_bytes!("../defaults/machine/MDF - 9mm - AIR - Machine.xml"),
    ),
    (
        "Plywood - 11mm - AIR - Machine.xml",
        include_bytes!("../defaults/machine/Plywood - 11mm - AIR - Machine.xml"),
    ),
    (
        "Plywood - 21mm - AIR - Machine.xml",
        include_bytes!("../defaults/machine/Plywood - 21mm - AIR - Machine.xml"),
    ),
    (
        "Plywood - 3mm - AIR - Machine.xml",
        include_bytes!("../defaults/machine/Plywood - 3mm - AIR - Machine.xml"),
    ),
    (
        "Plywood - 7mm - AIR - Machine.xml",
        include_bytes!("../defaults/machine/Plywood - 7mm - AIR - Machine.xml"),
    ),
    (
        "Stainless Steel - 1mm - AIR - 1.5S - Machine.xml",
        include_bytes!("../defaults/machine/Stainless Steel - 1mm - AIR - 1.5S - Machine.xml"),
    ),
    (
        "Stainless Steel - 1mm - N2 - 1.5S - Machine.xml",
        include_bytes!("../defaults/machine/Stainless Steel - 1mm - N2 - 1.5S - Machine.xml"),
    ),
    (
        "Stainless Steel - 2mm - AIR - 1.5S - Machine.xml",
        include_bytes!("../defaults/machine/Stainless Steel - 2mm - AIR - 1.5S - Machine.xml"),
    ),
    (
        "Stainless Steel - 2mm - N2 - 1.5S - Machine.xml",
        include_bytes!("../defaults/machine/Stainless Steel - 2mm - N2 - 1.5S - Machine.xml"),
    ),
    (
        "Stainless Steel - 3mm - AIR - 1.5S - Machine.xml",
        include_bytes!("../defaults/machine/Stainless Steel - 3mm - AIR - 1.5S - Machine.xml"),
    ),
    (
        "Stainless Steel - 3mm - N2 - 1.5S - Machine.xml",
        include_bytes!("../defaults/machine/Stainless Steel - 3mm - N2 - 1.5S - Machine.xml"),
    ),
    (
        "Stainless Steel - 4mm - AIR - 1.5S - Machine.xml",
        include_bytes!("../defaults/machine/Stainless Steel - 4mm - AIR - 1.5S - Machine.xml"),
    ),
    (
        "Stainless Steel - 4mm - N2 - 1.5S - Machine.xml",
        include_bytes!("../defaults/machine/Stainless Steel - 4mm - N2 - 1.5S - Machine.xml"),
    ),
    (
        "Stainless Steel - 5mm - AIR - 1.5S - Machine.xml",
        include_bytes!("../defaults/machine/Stainless Steel - 5mm - AIR - 1.5S - Machine.xml"),
    ),
    (
        "Stainless Steel - 5mm - N2 - 1.5S - Machine.xml",
        include_bytes!("../defaults/machine/Stainless Steel - 5mm - N2 - 1.5S - Machine.xml"),
    ),
];
