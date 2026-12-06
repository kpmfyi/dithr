#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StudySeries {
    Patchwork,
    Landscape,
    Monolith,
    Orbital,
    Fracture,
    Ultra,
    Media,
    Arc,
    Signal,
    Lattice,
    Automata,
}

impl StudySeries {
    pub const ALL: [StudySeries; 11] = [
        StudySeries::Patchwork,
        StudySeries::Landscape,
        StudySeries::Monolith,
        StudySeries::Orbital,
        StudySeries::Fracture,
        StudySeries::Ultra,
        StudySeries::Media,
        StudySeries::Arc,
        StudySeries::Signal,
        StudySeries::Lattice,
        StudySeries::Automata,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Patchwork => "Patchwork",
            Self::Landscape => "Landscape",
            Self::Monolith => "Monolith",
            Self::Orbital => "Orbital",
            Self::Fracture => "Fracture",
            Self::Ultra => "Ultra 4K",
            Self::Media => "Media",
            Self::Arc => "Arc",
            Self::Signal => "Signal",
            Self::Lattice => "Lattice",
            Self::Automata => "Automata",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct StudyInfo {
    pub shader_id: u32,
    pub name: &'static str,
    pub series: StudySeries,
    pub subtitle: &'static str,
    pub substeps: u32,
}

pub const STUDY_COUNT: usize = 78;

/// 78 museum-grade native Metal compute studies (M1–M5 ready + 10 Ultra 4K + 3 Physical Media).
pub const STUDIES: [StudyInfo; STUDY_COUNT] = [
    // Patchwork (01–13): 10 Architectural Quilts + 3 Instrument-Routed Stem Quilts
    StudyInfo { shader_id: 100, name: "Patchwork Quilt",  series: StudySeries::Patchwork, subtitle: "Classic asymmetric BSP: voids, horizon, curtains & chutes", substeps: 1 },
    StudyInfo { shader_id: 101, name: "Shear Horizon",    series: StudySeries::Patchwork, subtitle: "Editorial horizontal ribbons: plates, horizon & glitch", substeps: 1 },
    StudyInfo { shader_id: 102, name: "Brutalist Quilt",  series: StudySeries::Patchwork, subtitle: "High-density Swiss BSP: gated sort, shear & band-split", substeps: 1 },
    StudyInfo { shader_id: 103, name: "Tectonic Quilt",   series: StudySeries::Patchwork, subtitle: "Fault-sheared horizontal strata slipping cleanly on bars", substeps: 1 },
    StudyInfo { shader_id: 104, name: "Monolith Grid",    series: StudySeries::Patchwork, subtitle: "Column-and-lintel bays: span-gated sort, drip & dam sort", substeps: 1 },
    StudyInfo { shader_id: 105, name: "Redacted Ledger",  series: StudySeries::Patchwork, subtitle: "Dossier columns: row-slip shear, chunk drift & comb sort", substeps: 1 },
    StudyInfo { shader_id: 106, name: "Coffered Vault",   series: StudySeries::Patchwork, subtitle: "Nested brutalist bays: rim erosion, tear-melt & diffusion", substeps: 1 },
    StudyInfo { shader_id: 107, name: "Mainframe Bus",    series: StudySeries::Patchwork, subtitle: "Blade-rack slots: smear extrude, column sort & wind drift", substeps: 1 },
    StudyInfo { shader_id: 108, name: "Cantilever Loom",  series: StudySeries::Patchwork, subtitle: "Stepped cross-bays: bi-axis sort, erosion & pixel melt", substeps: 1 },
    StudyInfo { shader_id: 109, name: "Brutalist Archive",series: StudySeries::Patchwork, subtitle: "12–16 bay master quilt mixing all 15 stateful pixel-sorters", substeps: 1 },
    StudyInfo { shader_id: 114, name: "Stem Console",     series: StudySeries::Patchwork, subtitle: "5-zone mixer: Kick, Snare, Vocal, Hi-Hat & Bass pixel-bays", substeps: 1 },
    StudyInfo { shader_id: 115, name: "Drum & Lead Quilt",series: StudySeries::Patchwork, subtitle: "Swiss BSP where each bay freezes or sorts to its own stem", substeps: 1 },
    StudyInfo { shader_id: 116, name: "Percussion Strata",series: StudySeries::Patchwork, subtitle: "5 frequency-stacked bands (Hat → Kick) gated by instruments", substeps: 1 },

    // Landscape (14–23): 10 Shared-Panorama Brutalist Lens Quilts
    StudyInfo { shader_id: 120, name: "Alpine Panorama",  series: StudySeries::Landscape, subtitle: "4-layer alpine peaks & glacial lake sliced by print lenses", substeps: 1 },
    StudyInfo { shader_id: 121, name: "Solar Eclipse",    series: StudySeries::Landscape, subtitle: "Monumental eclipse corona & water path in monolith columns", substeps: 1 },
    StudyInfo { shader_id: 122, name: "Desert Monolith",  series: StudySeries::Landscape, subtitle: "Layered canyon mesas & sweeping dunes with negative/sort cuts", substeps: 1 },
    StudyInfo { shader_id: 123, name: "Timberline Cut",   series: StudySeries::Landscape, subtitle: "Cantilever cross-lenses slicing pine ridge & moonlit lake", substeps: 1 },
    StudyInfo { shader_id: 124, name: "Storm Rack",       series: StudySeries::Landscape, subtitle: "Blade-rack slots slicing storm-cloud anvil & rolling swells", substeps: 1 },
    StudyInfo { shader_id: 125, name: "Tidal Panorama",   series: StudySeries::Landscape, subtitle: "3-layer breaking ocean waves with telephoto & pixel-sort bays", substeps: 1 },
    StudyInfo { shader_id: 126, name: "Canyon Columns",   series: StudySeries::Landscape, subtitle: "Swiss monolith columns slicing layered Grand Canyon strata", substeps: 1 },
    StudyInfo { shader_id: 127, name: "Arctic Fjord",     series: StudySeries::Landscape, subtitle: "Coffered vault lenses over polar aurora, glacier & ice floes", substeps: 1 },
    StudyInfo { shader_id: 128, name: "Polar Ledger",     series: StudySeries::Landscape, subtitle: "Editorial dossier bays slicing aurora curtain & ice cliffs", substeps: 1 },
    StudyInfo { shader_id: 129, name: "Eclipse Vault",    series: StudySeries::Landscape, subtitle: "Coffered celestial frame over eclipsed sun & twin ridges", substeps: 1 },

    // Monolith (24–28): 5 Brutalist Megastructure Shared-Panorama Lens Quilts
    StudyInfo { shader_id: 130, name: "Concrete Aqueduct",series: StudySeries::Monolith,  subtitle: "Multi-tier brutalist viaduct arches receding in atmospheric fog", substeps: 1 },
    StudyInfo { shader_id: 131, name: "Brutalist Citadel",series: StudySeries::Monolith,  subtitle: "Stepped concrete ziggurats & cantilevered monolith towers", substeps: 1 },
    StudyInfo { shader_id: 132, name: "Radar Array",      series: StudySeries::Monolith,  subtitle: "Giant deep-space parabolic dishes & brutalist pylons", substeps: 1 },
    StudyInfo { shader_id: 133, name: "Dam Spillway",     series: StudySeries::Monolith,  subtitle: "Towering hydroelectric monolith wall with vertical water chutes", substeps: 1 },
    StudyInfo { shader_id: 134, name: "Skybridge Span",   series: StudySeries::Monolith,  subtitle: "Colossal suspension towers & taut geometric cables over void", substeps: 1 },

    // Orbital (29–33): 5 Celestial & Planetary Cartography Lens Quilts
    StudyInfo { shader_id: 135, name: "Ringed Gas Giant", series: StudySeries::Orbital,   subtitle: "Tilted ringed planet looming over a stark cratered moon rim", substeps: 1 },
    StudyInfo { shader_id: 136, name: "Lunar Mare",       series: StudySeries::Orbital,   subtitle: "Terraced lunar crater horizon & Earthrise in 1-bit starfield", substeps: 1 },
    StudyInfo { shader_id: 137, name: "Solar Prominence", series: StudySeries::Orbital,   subtitle: "Curving plasma-flare arcs erupting off a halftone solar limb", substeps: 1 },
    StudyInfo { shader_id: 138, name: "Binary Eclipse",   series: StudySeries::Orbital,   subtitle: "Twin overlapping celestial bodies & stepped light rings", substeps: 1 },
    StudyInfo { shader_id: 139, name: "Orbital Station",  series: StudySeries::Orbital,   subtitle: "Rotating ring-habitat & docking spire over planetary limb", substeps: 1 },

    // Fracture (34–45): 12 Curated Entropy, Warped, Sheared & Self-Rebuilding Worlds
    StudyInfo { shader_id: 140, name: "Entropy Melt",     series: StudySeries::Fracture,  subtitle: "Brutalist slabs fracture, melt downward & re-crystallize on bars", substeps: 1 },
    StudyInfo { shader_id: 141, name: "Torn Tape",        series: StudySeries::Fracture,  subtitle: "Opposing horizontal magnetic-tape shear & beat-locked snap-back", substeps: 1 },
    StudyInfo { shader_id: 142, name: "Shard Loom",       series: StudySeries::Fracture,  subtitle: "Diagonal 45° pixel shards cross-shearing & re-weaving cleanly", substeps: 1 },
    StudyInfo { shader_id: 143, name: "Decay & Mend",     series: StudySeries::Fracture,  subtitle: "Creeping pixel dust erosion healed by a crisp horizontal sweep", substeps: 1 },
    StudyInfo { shader_id: 144, name: "Shattered Alpine", series: StudySeries::Fracture,  subtitle: "Seismic fault-sheared mountain range sorting & rebuilding peaks", substeps: 1 },
    StudyInfo { shader_id: 145, name: "Warped Eclipse",   series: StudySeries::Fracture,  subtitle: "Gravitational ripple warp + melting corona healing back to ring", substeps: 1 },
    StudyInfo { shader_id: 146, name: "Sheared Storm",    series: StudySeries::Fracture,  subtitle: "Wind-sheared ocean wave ribbons drifting apart & locking on bars", substeps: 1 },
    StudyInfo { shader_id: 147, name: "Eroded Canyon",    series: StudySeries::Fracture,  subtitle: "Sandblasted mesas dissolving into wind streaks & re-condensing", substeps: 1 },
    StudyInfo { shader_id: 148, name: "Broken Aqueduct",  series: StudySeries::Fracture,  subtitle: "Crumbling concrete viaduct arches rebuilt by upward scan sweep", substeps: 1 },
    StudyInfo { shader_id: 149, name: "Glitched Citadel", series: StudySeries::Fracture,  subtitle: "Slip-faulted monolith skyline pixel-sorting & snapping back", substeps: 1 },
    StudyInfo { shader_id: 150, name: "Fractured Saturn", series: StudySeries::Fracture,  subtitle: "Comb-sorted planetary rings tearing across space & re-aligning", substeps: 1 },
    StudyInfo { shader_id: 151, name: "Rebuilding Station",series: StudySeries::Fracture, subtitle: "Orbital habitat scattering into 4×4 clusters & re-assembling", substeps: 1 },

    // Ultra 4K (46–51): Heavyweight 3D Raymarched, Relativistic, Volumetric & Fractal Showcase
    StudyInfo { shader_id: 160, name: "Menger Cathedral", series: StudySeries::Ultra,     subtitle: "64-step 3D SDF brutalist fractal colonnade + soft shadows", substeps: 1 },
    StudyInfo { shader_id: 161, name: "Gargantua Lens",   series: StudySeries::Ultra,     subtitle: "64-step relativistic gravitational-lensing black hole & disk", substeps: 1 },
    StudyInfo { shader_id: 162, name: "Volumetric Alps",  series: StudySeries::Ultra,     subtitle: "3D raymarched alpine range + cast shadows + volumetric clouds", substeps: 1 },
    StudyInfo { shader_id: 163, name: "Mandelbulb Spire", series: StudySeries::Ultra,     subtitle: "56-step 3D power-8 Mandelbulb fractal + rim/AO + lens cuts", substeps: 1 },
    StudyInfo { shader_id: 164, name: "Canyon Flythrough",series: StudySeries::Ultra,     subtitle: "64-step 3D raymarched sandstone canyon, arches & sun shafts", substeps: 1 },
    StudyInfo { shader_id: 165, name: "Abyssal Caustics", series: StudySeries::Ultra,     subtitle: "3D submerged brutalist pillars + domain-warped water caustics", substeps: 1 },
    StudyInfo { shader_id: 166, name: "Ice Cavern Run",   series: StudySeries::Ultra,     subtitle: "First-person 3D flight through glacial caves & crevasse light", substeps: 1 },
    StudyInfo { shader_id: 167, name: "Megacity Trench",  series: StudySeries::Ultra,     subtitle: "Low-altitude 3D flight down brutalist skyscrapers & skybridges", substeps: 1 },
    StudyInfo { shader_id: 168, name: "Redwood Gorge",    series: StudySeries::Ultra,     subtitle: "First-person 3D glide through giant sequoia trunks & mist shafts", substeps: 1 },
    StudyInfo { shader_id: 169, name: "Asteroid Corridor",series: StudySeries::Ultra,     subtitle: "First-person 3D spaceflight weaving through cratered asteroids", substeps: 1 },

    // Media (56–58): Physical Media Tactile Shaders (Vinyl, Optical CD, Cassette Deck)
    StudyInfo { shader_id: 170, name: "Vinyl Platter",    series: StudySeries::Media,     subtitle: "Top-down 33⅓ RPM spinning record, microgrooves & rotating label", substeps: 1 },
    StudyInfo { shader_id: 171, name: "Compact Disc",     series: StudySeries::Media,     subtitle: "Top-down spinning optical CD with prismatic diffraction fans", substeps: 1 },
    StudyInfo { shader_id: 172, name: "Cassette Deck",    series: StudySeries::Media,     subtitle: "Front-facing clear-shell cassette with spinning reels & moving tape", substeps: 1 },

    // Arc (11–14): Continuous Full-Canvas Song-Section Studies
    StudyInfo { shader_id: 110, name: "Harmonic Bloom",   series: StudySeries::Arc,      subtitle: "Full-canvas Gray-Scott coral on Chladni eigenmodes", substeps: 3 },
    StudyInfo { shader_id: 111, name: "Critical Cascade", series: StudySeries::Arc,      subtitle: "Full-canvas distributed Abelian sandpile avalanches", substeps: 3 },
    StudyInfo { shader_id: 112, name: "Ising Annealing",  series: StudySeries::Arc,      subtitle: "Shatters hot on Beat 1, cools into giant continents", substeps: 2 },
    StudyInfo { shader_id: 113, name: "Strata Scroll",    series: StudySeries::Arc,      subtitle: "Full-bleed scrolling pixel-sorted harmonic strata", substeps: 1 },

    // Signal (15–20): Faithful ports of Dithr's iconic First 5 + Shock Cleave
    StudyInfo { shader_id: 0,   name: "Broken LCD",       series: StudySeries::Signal,   subtitle: "Unequal row spans + odd-even pixel sort", substeps: 1 },
    StudyInfo { shader_id: 1,   name: "Crosscurrent",     series: StudySeries::Signal,   subtitle: "Alternating axis sort + river transport", substeps: 1 },
    StudyInfo { shader_id: 2,   name: "Undertow",         series: StudySeries::Signal,   subtitle: "Rotating wake transport + contour eddies", substeps: 1 },
    StudyInfo { shader_id: 3,   name: "Downpour",         series: StudySeries::Signal,   subtitle: "Vertical chute rain + spectrum columns", substeps: 1 },
    StudyInfo { shader_id: 4,   name: "Faultline",        series: StudySeries::Signal,   subtitle: "Diagonal compare-exchange + seismic slip", substeps: 1 },
    StudyInfo { shader_id: 8,   name: "Shock Cleave",     series: StudySeries::Signal,   subtitle: "Horizontal tectonic fracture bands", substeps: 1 },

    // Lattice (21–25): Multi-substep PDE & wave physics
    StudyInfo { shader_id: 5,   name: "Turing Coral",     series: StudySeries::Lattice,  subtitle: "Gray-Scott reaction-diffusion compute", substeps: 3 },
    StudyInfo { shader_id: 12,  name: "FitzHugh Pulse",   series: StudySeries::Lattice,  subtitle: "Excitable action-potential wave fronts", substeps: 2 },
    StudyInfo { shader_id: 14,  name: "Wave Membrane",    series: StudySeries::Lattice,  subtitle: "2D damped wave PDE with harmonic ripples", substeps: 2 },
    StudyInfo { shader_id: 17,  name: "Swift Buckling",   series: StudySeries::Lattice,  subtitle: "Swift-Hohenberg striped labyrinth PDE", substeps: 2 },
    StudyInfo { shader_id: 18,  name: "Vortex Shed",      series: StudySeries::Lattice,  subtitle: "Advected curl-vorticity wake eddies", substeps: 2 },

    // Automata (26–30): Exact discrete CA & critical systems
    StudyInfo { shader_id: 6,   name: "RPS Vortex",       series: StudySeries::Automata, subtitle: "5-state cyclic predator-prey spirals", substeps: 1 },
    StudyInfo { shader_id: 23,  name: "Brian's Brain",    series: StudySeries::Automata, subtitle: "3-state firing/refractory electric gliders", substeps: 1 },
    StudyInfo { shader_id: 27,  name: "Rule 110 Loom",    series: StudySeries::Automata, subtitle: "Scrolling 1D Turing-complete spacetime", substeps: 1 },
    StudyInfo { shader_id: 30,  name: "Powder Strata",    series: StudySeries::Automata, subtitle: "Granular falling-sand sedimentary piles", substeps: 2 },
    StudyInfo { shader_id: 60,  name: "Frost Ferns",      series: StudySeries::Automata, subtitle: "Stillness-crystallizing ice dendrites", substeps: 2 },
];

pub fn study_info(idx: usize) -> StudyInfo {
    STUDIES[idx.min(STUDY_COUNT - 1)]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubmoduleTier {
    Calm,
    Local,
    Kinetic,
}

impl SubmoduleTier {
    pub fn label(self) -> &'static str {
        match self {
            Self::Calm => "Calm",
            Self::Local => "Local",
            Self::Kinetic => "Kinetic",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SubmoduleInfo {
    pub id: u32,
    pub code: &'static str,
    pub name: &'static str,
    pub tier: SubmoduleTier,
    pub note: &'static str,
}

pub const SUBMODULE_COUNT: usize = 24;

/// 24 distinct flat-grid Patchwork submodules (M01–M09 classic + M10–M24 new Brutalist suite).
pub const SUBMODULES: [SubmoduleInfo; SUBMODULE_COUNT] = [
    // Classic 9 (M01–M09)
    SubmoduleInfo { id: 0,  code: "M01", name: "Ink Void Sparks",    tier: SubmoduleTier::Calm,    note: "Solid ink/paper void with sparse 2-px drifting sparks" },
    SubmoduleInfo { id: 1,  code: "M02", name: "Halftone Plate",     tier: SubmoduleTier::Calm,    note: "Rock-still quantized flat tone plate holding across bars" },
    SubmoduleInfo { id: 2,  code: "M03", name: "Eroded Horizon",     tier: SubmoduleTier::Calm,    note: "Organic ridge silhouette with 2-px rim pixel erosion" },
    SubmoduleInfo { id: 3,  code: "M04", name: "Dither Curtain",     tier: SubmoduleTier::Local,   note: "Quiet slab swept by a single slow-gliding dither band" },
    SubmoduleInfo { id: 4,  code: "M05", name: "Crawling Clusters",  tier: SubmoduleTier::Local,   note: "3–6 tiny crisp pixel blocks drifting with 1-px trails" },
    SubmoduleInfo { id: 5,  code: "M06", name: "Glitch Notch",       tier: SubmoduleTier::Local,   note: "Freeze-hold stepped horizontal notch bars (steps ~2.5s)" },
    SubmoduleInfo { id: 6,  code: "M07", name: "Sawtooth Chute",     tier: SubmoduleTier::Kinetic, note: "Vertical zigzag / sawtooth moiré ribbon" },
    SubmoduleInfo { id: 7,  code: "M08", name: "LCD Pixel Sort",     tier: SubmoduleTier::Kinetic, note: "Deliberate odd-even broken-LCD compare-exchange sort" },
    SubmoduleInfo { id: 8,  code: "M09", name: "Rule 110 Loom",      tier: SubmoduleTier::Kinetic, note: "Slow-clocked 1D cellular automaton (15 rows/sec)" },

    // Stateful Pixel-Sorting & Pixel-Transport Suite (M10–M24)
    SubmoduleInfo { id: 9,  code: "M10", name: "Span-Gated H-Sort",  tier: SubmoduleTier::Local,   note: "Horizontal odd-even pixel sort bounded by immovable bright dams" },
    SubmoduleInfo { id: 10, code: "M11", name: "Gravity Pixel Drip", tier: SubmoduleTier::Local,   note: "Individual pixels detach & fall 1 px/tick into sorted piles" },
    SubmoduleInfo { id: 11, code: "M12", name: "Row-Slip Shear",     tier: SubmoduleTier::Calm,    note: "Holds still, then slides 3-px horizontal pixel strips sideways" },
    SubmoduleInfo { id: 12, code: "M13", name: "Column-Drop Sort",   tier: SubmoduleTier::Kinetic, note: "Vertical odd-even pixel sort down alternating columns" },
    SubmoduleInfo { id: 13, code: "M14", name: "Diagonal Fault Sort",tier: SubmoduleTier::Local,   note: "45° diagonal compare-exchange pushing sheared pixel wedges" },
    SubmoduleInfo { id: 14, code: "M15", name: "Pixel Smear Extrude",tier: SubmoduleTier::Calm,    note: "Sparse trigger pixels pull crisp 1-px broken-LCD streaks" },
    SubmoduleInfo { id: 15, code: "M16", name: "Block-Chunk Drift",  tier: SubmoduleTier::Local,   note: "Transports intact 6-px horizontal pixel clusters across the grid" },
    SubmoduleInfo { id: 16, code: "M17", name: "Rim Pixel Erosion",  tier: SubmoduleTier::Calm,    note: "Rock-still masses; only 1-px boundary pixels slowly swap" },
    SubmoduleInfo { id: 17, code: "M18", name: "Band-Split Sort",    tier: SubmoduleTier::Local,   note: "25% of horizontal LCD bands sort while 75% hold frozen" },
    SubmoduleInfo { id: 18, code: "M19", name: "Comb-Gap Sort",      tier: SubmoduleTier::Kinetic, note: "4-px comb-gap compare-exchange creating braided pixel strata" },
    SubmoduleInfo { id: 19, code: "M20", name: "Pixel Wind Scatter", tier: SubmoduleTier::Local,   note: "Single edge pixels break off & drift across voids until sticking" },
    SubmoduleInfo { id: 20, code: "M21", name: "Vertical Tear-Melt", tier: SubmoduleTier::Local,   note: "Select vertical pixel columns slowly stretch & melt downward" },
    SubmoduleInfo { id: 21, code: "M22", name: "Bi-Axis Cross-Sort", tier: SubmoduleTier::Kinetic, note: "Alternates horizontal & vertical pixel sort every 64 frames" },
    SubmoduleInfo { id: 22, code: "M23", name: "Cluster Diffusion",  tier: SubmoduleTier::Calm,    note: "Mass-conserving adjacent pixel swaps migrating organic clusters" },
    SubmoduleInfo { id: 23, code: "M24", name: "Threshold Dam Sort", tier: SubmoduleTier::Local,   note: "Locks ink & paper extremes; sorts only trapped midtone pixels" },
];
