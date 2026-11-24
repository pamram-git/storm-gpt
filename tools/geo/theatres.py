"""STORM theatres (study E8, lot P10.99): extent of each theatre and of its combat zone.

Boxes in whole degrees, west/south inclusive, east/north exclusive (one file per degree cell).
- theatre: relief at 90 m and 450 m, vector map, display tiles;
- combat:  relief at 30 m, bare earth (FABDEM) and land cover (WorldCover), for ground vehicles;
- sea:     name of the ocean climatology file, ocean/<sea>-sound.stoc.
"""
THEATRES = {
    # Decisions of P, 17/11/2026 (study E8 and lot P2).
    "baltique": dict(theatre=dict(west=9, south=53, east=31, north=66),
                     combat=dict(west=17, south=53, east=29, north=60), sea="baltic"),
    # Decision of P, 24/11/2026 (lot P10.99): the whole Black Sea with the Bosporus, the Sea of
    # Azov and the coasts around them; combat zone from Constanta to Novorossiysk, Odesa, Crimea,
    # Kherson and Zaporizhzhia.
    "mer-noire": dict(theatre=dict(west=26, south=40, east=42, north=49),
                      combat=dict(west=28, south=43, east=38, north=48), sea="black-sea"),
}


def get(name):
    if name not in THEATRES:
        raise SystemExit(f"unknown theatre {name!r}: one of {', '.join(THEATRES)}")
    return THEATRES[name]
