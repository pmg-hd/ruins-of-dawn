//! Level description and the builder the areas use to fill it. Nothing here touches the GPU or the physics engine.
use super::shapes::{Buf, Frame3};
use crate::{
    chapter::Chapter,
    types::*,
    world::{
        CameraHint, Checkpoint, ClimbWall, GrapplePoint, Ledge, Pole, Spawn, SpawnKind, Usable, UseKind, Watch,
        physics::Surface,
        terrain::{Island, Lawn, Thicket, Waterfall},
    },
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Look of a surface; `kit::materials` turns each one into a renderer material.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Mat {
    Stone,
    StoneDeep,
    Paving,
    PavingDeep,
    Rock,
    Ground,
    Path,
    Trim,
    /// Smooth carved stone of the statues.
    Marble,
    Gold,
    /// Ornamental band; the texture repeats along U and fills V.
    Frieze,
    Wood,
    Kit,
    KitDeep,
    Glow,
    Ember,
    Mural,
    /// Sleeping rune: dark until something wakes it up.
    Rune,
    Leaf,
    Vine,
    Banner,
    Grass,
    /// Standing sheet of a waterfall.
    Fall,
    Streak,
    Shaft,
    Mist,
    Water,
    /// The port city: painted plaster, roof tiles, the sheet of windows and doors, and plain cloth.
    Plaster,
    Tiles,
    Pane,
    Cloth,
    Silver,
    Magma,
    /// What the wind moves, see `cloth.rs`, and what breaks, see `wares.rs`. Both are painted by their vertices.
    Sail,
    Ware,
    /// The stone of the place in one piece, without joints: what is carved from a single block or moved as one.
    Carved,
}
impl Mat {
    pub const ALL: [Mat; 36] = [
        Mat::Stone,
        Mat::StoneDeep,
        Mat::Paving,
        Mat::PavingDeep,
        Mat::Rock,
        Mat::Ground,
        Mat::Path,
        Mat::Trim,
        Mat::Marble,
        Mat::Gold,
        Mat::Frieze,
        Mat::Wood,
        Mat::Kit,
        Mat::KitDeep,
        Mat::Glow,
        Mat::Ember,
        Mat::Mural,
        Mat::Rune,
        Mat::Leaf,
        Mat::Vine,
        Mat::Banner,
        Mat::Grass,
        Mat::Fall,
        Mat::Streak,
        Mat::Shaft,
        Mat::Mist,
        Mat::Water,
        Mat::Plaster,
        Mat::Tiles,
        Mat::Pane,
        Mat::Cloth,
        Mat::Silver,
        Mat::Magma,
        Mat::Sail,
        Mat::Ware,
        Mat::Carved,
    ];
}

/// Section of the level, used for culling and for choosing the palette.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub enum Area {
    #[default]
    Cliffs,
    Clearing,
    Exterior,
    /// Outer walls and roofs.
    Shell,
    Vista,
    Nave,
    Puzzle,
    Guard,
    Abyss,
    Shaft,
    Arena,
    Relic,
    /// Sunken court: the open middle and what surrounds it.
    Court,
    TileHall,
    ClockHall,
    RootHall,
    /// The gorge behind it, the hollow included, and the cistern in the rock.
    Wadi,
    Cistern,
    /// The port city: its streets and squares, the walled garden, the wharf behind the arsenal, and two buildings from inside.
    Town,
    Yard,
    Garden,
    Wharf,
    Aurora,
    Canvas,
    Store,
    Tower,
    Necropolis,
    Vault,
    Highlands,
    /// What furnishes a room of Kaia's house; the number is its place in `home::ROOMS`.
    Room(u8),
    /// A place in the city under roots that land and walls hide from elsewhere, in the open and below a roof. `roots::hides` knows when.
    Ward(u8),
    Hall(u8),
}
impl Area {
    pub fn indoors(self) -> bool {
        matches!(self, Area::Nave | Area::Puzzle | Area::Guard | Area::Abyss | Area::Shaft | Area::Relic | Area::TileHall | Area::ClockHall | Area::RootHall | Area::Cistern | Area::Store | Area::Tower | Area::Vault | Area::Hall(_))
    }
    /// Whether the area can be seen from a camera at `eye`; walls hide it everywhere else. The doorways of the temple are in line, so
    /// with the gates open some rooms are seen from far away. What the great door frames of the outdoors is added when painting.
    pub fn shows_from(self, eye: Vec3) -> bool {
        let z = eye.z;
        let (from, to) = match self {
            // Hollow only where the nave can be seen through the door.
            Area::Highlands | Area::Necropolis | Area::Vault | Area::Ward(_) | Area::Hall(_) => return true,
            Area::Room(k) => return super::home::sees(k as usize, eye),
            Area::Shell => return !(203.4..372.0).contains(&z),
            Area::Vista => return !(216.0..372.0).contains(&z),
            Area::Cliffs => (-1e3, 216.0),
            Area::Clearing => (-1e3, 216.0),
            Area::Exterior => (-1e3, 376.0),
            Area::Nave => (150.0, 376.0),
            Area::Puzzle => (190.0, 376.0),
            Area::Guard => (200.0, 376.0),
            Area::Abyss => (200.0, 1e3),
            Area::Shaft => (200.0, 1e3),
            Area::Arena => (358.0, 1e3),
            Area::Relic => (366.0, 1e3),
            // The doors on both sides of the court face each other.
            Area::Court => (-1e3, 125.0),
            Area::Wadi => return super::court::sees_wadi(eye),
            Area::Cistern => return super::court::sees_cistern(eye),
            Area::TileHall => return super::court::sees_tiles(eye),
            Area::ClockHall => return super::court::sees_clock(eye),
            Area::RootHall => return super::court::sees_roots(eye),
            Area::Town | Area::Yard | Area::Garden | Area::Wharf | Area::Aurora | Area::Canvas | Area::Store | Area::Tower => return super::harbour::sees(self, eye),
        };
        (from..to).contains(&z)
    }
}

/// Geometry grouped by material.
pub type Model = BTreeMap<Mat, Buf>;
pub fn buf(m: &mut Model, mat: Mat) -> &mut Buf {
    m.entry(mat).or_insert_with(|| Buf { uv_scale: tile(mat), ..Default::default() })
}
/// Metres covered by one repeat of each texture.
pub fn tile(mat: Mat) -> f32 {
    match mat {
        Mat::Rock => 7.0,
        Mat::Ground | Mat::Path => 9.0,
        Mat::Paving | Mat::PavingDeep => 5.0,
        Mat::Marble | Mat::Tiles | Mat::Carved => 3.0,
        Mat::Plaster => 9.0,
        Mat::Gold | Mat::Trim => 1.2,
        _ => 4.0,
    }
}

#[derive(Clone, Debug)]
pub enum Shape {
    Box { center: Vec3, half: Vec3, rot: Quat },
    Mesh { verts: Vec<Vec3>, idx: Vec<u32> },
}
#[derive(Clone, Debug)]
pub struct Collider {
    pub shape: Shape,
    pub surface: Surface,
}

/// Static geometry of one grid cell.
#[derive(Clone, Debug)]
pub struct Chunk {
    pub area: Area,
    pub model: Model,
}

/// Facts the world remembers. Each one is already true when restoring its `done_by` checkpoint or a later one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Flag {
    ClearingWon,
    WestSeal,
    EastSeal,
    DoorOpen,
    AlcoveOpen,
    PlatesHeld,
    PuzzleSolved,
    GuardSealed,
    GuardWon,
    ArenaSealed,
    BossWon,
    RelicTaken,
    /// Sunken court: doors of the side halls, the one that shuts by itself, the three suns, the great gate and the last fight.
    TilesOpen,
    ClockOpen,
    ClockRuns,
    ClockWon,
    TilesSun,
    ClockSun,
    HighSun,
    RootsOpen,
    RootsSealed,
    RootsWon,
    /// Behind it: the seed is hers, the two sluices, the water in the canal, and the fight at the tree.
    SeedTaken,
    HighFlow,
    DeepFlow,
    Flow,
    TreeSealed,
    TreeWon,
    /// Marenza. Retain all six original deed names for saves.
    StoreChain,
    TowerChain,
    GardenOpen,
    GardenChain,
    ArsenalOpen,
    WharfWon,
    BoatDocked,
    ClockStopped,
    ChapelOpen,
    ShipReady,
    TideBell,
    ThirdPage,
    PinTaken,
    SluiceOpen,
    CraneWest,
    CraneEast,
    FoundryOpen,
    TowEye,
    SailRaised,
    VaneFree,
    ChoirOpen,
    ChainLowered,
    // The scales remember partial loads, even when a jar is removed.
    SandStep,
    Turned,
    Shadow,
    JarOne,
    JarTwo,
    JarThree,
    Balance,
    Drain,
    Lid,
    SandBank,
    Niche,
    Oar,
    OarRested,
    DartOne,
    DartTwo,
    WadiWon,
    SphinxWon,
    LotusWon,
    ZenithWon,
    BasinWon,
    FloodWon,
    TerraceWon,
    PyramidWon,
    SouthLotus,
    NorthLotus,
    SledFree,
    RayAligned,
    Weir,
    Sluice,
    Tension,
    ScreenOff,
    Cable,
    Reed,
    ForkSet,
    Filled,
    Perch,
    Beat,
    FarDrain,
    NearStop,
    Pawl,
    BronzeSeed,
    Trunk,
    BellRope,
    Stove,
    Cloth,
    Heat,
    Vent,
    Trap,
    Flue,
    LowBaffle,
    HighBaffle,
    Thaw,
    WindDrive,
    Ladder,
    BellStop,
    EngravedChime,
    CanalPaddle,
    FlourGate,
    Mill,
    WheelPath,
    Duct,
    Inlet,
    Outlet,
    Fan,
    WindPath,
    Vine,
    Basket,
    GardenRoot,
    Service,
    ArchivePower,
    AllWards,
    Brake,
    Globe,
    Wave,
    LeafStone,
    NamesLift,
    Sleeve,
    WellCap,
    CitySeal,
    TipBridge,
    LampGrate,
    PumpDrain,
    Ratchet,
    RailUp,
    InspectMirror,
    ShortRail,
    BellTest,
    Dispatch,
    HandBrake,
    LoadAshore,
    CableLoop,
    JawLift,
    SafetyCatch,
    CopperStamp,
    YardFork,
    YardTub,
    Pumice,
    SaltFlap,
    HeaderTank,
    HammerLock,
    RibCart,
    RibReady,
    RibSocket,
    MiddleSpout,
    GlassCast,
    SprayShield,
    SeaValve,
    VentOpen,
    ArrestCar,
    BlackLens,
    TransitStep,
    CloudScreen,
    MirrorDrain,
    CrescentRail,
    MoonAligned,
    IrisLeaf,
    LowerPrism,
    BeamReady,
    StarAperture,
    HorizonRay,
    StarDisk,
    TrackShoe,
    BirdAligned,
    Astrolabe,
    JarVent,
    BathShutter,
    Towline,
    Diversion,
    FerryRudder,
    SchoolBell,
    ReserveFeed,
    VentClosed,
    MarketClosed,
    ArchFeed,
    AirLock,
    TailPin,
    PearlWeight,
    BeaconLatch,
    Compass,
    GuardSeat,
    StagPanel,
    ChoirStep,
    ShieldCrypt,
    WestHalf,
    BoarScreen,
    SpearRack,
    Belfry,
    EastHalf,
    BothWings,
    LinkWings,
    DeckWest,
    DeckEast,
    DeckNorth,
    BenchOne,
    RatchetDoor,
    BenchTwo,
    FalconPerch,
    IvoryRook,
    // The quarry and the summit store their physical intermediate poses.
    // Append to keep the numeric order of earlier deeds intact.
    CrownCentre,
    CrownEast,
    BandCentre,
    BandEast,
    BaseCentre,
    BaseEast,
    HungCrown,
    HungBand,
    HungBase,
    SmallEighth,
    SmallQuarter,
    SmallHalf,
    BlueEighth,
    BlueQuarter,
    BlueHalf,
    RedEighth,
    RedQuarter,
    RedHalf,
    FlameQuarter,
    FlameHalf,
    AshQuarter,
    AshHalf,
    CoilQuarter,
    CoilHalf,
    HearthQuarter,
    HearthHalf,
    SilkOne,
    SilkTwo,
    SilkThree,
    SilkFour,
    SilkFive,
    SilkSix,
    HotOne,
    HotTwo,
    HotFour,
    HotEight,
    ColdOne,
    ColdTwo,
    ColdFour,
    ColdEight,
    BellRankOne,
    BellRankTwo,
    BellRankFour,
    BellRankEight,
    BellRankSixteen,
    ShoalBit0,
    ShoalBit1,
    ShoalBit2,
    ShoalBit3,
    ShoalBit4,
    ShoalBit5,
    ShoalBit6,
    ShoalBit7,
    ShoalBit8,
    ShoalBit9,
    ShoalBit10,
    ShoalBit11,
    ShoalBit12,
    ShoalBit13,
    ShoalBit14,
    ShoalBit15,
    LessonBit0,
    LessonBit1,
    LessonBit2,
    KeelBit0,
    KeelBit1,
    KeelBit2,
    KeelBit3,
    LampBit0,
    LampBit1,
    LampBit2,
    LampBit3,
    LampBit4,
    LampBit5,
    AssayBit0,
    AssayBit1,
    AssayBit2,
    AssayBit3,
    AssayBit4,
    StencilBit0,
    StencilBit1,
    StencilBit2,
    StencilBit3,
    StencilBit4,
    StencilBit5,
    StencilBit6,
    ShuntBit0,
    ShuntBit1,
    ShuntBit2,
    ShuntBit3,
    ShuntBit4,
    ShuntBit5,
    ShuntBit6,
    ShuntBit7,
    SignalBit0,
    SignalBit1,
    SignalBit2,
    BoilerBit0,
    BoilerBit1,
    BoilerBit2,
    BoilerBit3,
    BoilerBit4,
    BoilerBit5,
    PosternBit0,
    PosternBit1,
    PosternBit2,
    PosternBit3,
    PosternBit4,
    RookBit0,
    RookBit1,
    RookBit2,
    RookBit3,
    RookBit4,
    RookBit5,
    RookBit6,
    AntlerBit0,
    AntlerBit1,
    AntlerBit2,
    AntlerBit3,
    AntlerBit4,
    TuskBit0,
    TuskBit1,
    TuskBit2,
    TuskBit3,
    TuskBit4,
    RoseBit0,
    RoseBit1,
    RoseBit2,
    RoseBit3,
    RoseBit4,
    RoseBit5,
    RoseBit6,
    RoseBit7,
    PikeBit0,
    PikeBit1,
    PikeBit2,
    PikeBit3,
    PikeBit4,
    KnellBit0,
    KnellBit1,
    KnellBit2,
    HawkBit0,
    HawkBit1,
    HawkBit2,
    RookCrown,
    MoonBit0,
    MoonBit1,
    MoonBit2,
    CoalVeil0,
    CoalVeil1,
    CoalVeil2,
    CoalVeil3,
    SpumeVeil0,
    SpumeVeil1,
    SpumeVeil2,
    SpumeVeil3,
    SpumeVeil4,
    SaltLevel0,
    SaltLevel1,
    SaltLevel2,
    SaltLevel3,
    SaltLevel4,
    SteamLevel0,
    SteamLevel1,
    SteamLevel2,
    SteamLevel3,
    SteamLevel4,
    YokeStop0,
    YokeStop1,
    YokeStop2,
    YokeStop3,
    YokeStop4,
    YokeStop5,
    CrookTurn0,
    CrookTurn1,
    CrookTurn2,
    CrookTurn3,
    CrookTurn4,
    CrookTurn5,
    CrookTurn6,
    CrookTurn7,
    BrakeRing0,
    BrakeRing1,
    BrakeRing2,
    BrakeRing3,
    BrakeRing4,
    FirstPour,
    SecondPour,
    OuterSpout,
    EvenHead,
    ThirdPour,
    DyeLath0,
    DyeLath1,
    DyeLath2,
    DyeLath3,
    DyeLath4,
    DyeLath5,
    DyeLath6,
    LockLath0,
    LockLath1,
    LockLath2,
    LockLath3,
    LockLath4,
    LockLath5,
    LockLath6,
    LockLath7,
    LockLath8,
    LockLath9,
    Slack0,
    Slack1,
    Reed0,
    Reed1,
    Reed2,
    Reed3,
    Reed4,
    Reed5,
    Reed6,
    Orchard0,
    Orchard1,
    Orchard2,
    Orchard3,
    Orchard4,
    WellStone0,
    WellStone1,
    WellStone2,
    WellStone3,
    WellStone4,
    WellStone5,
    CityMap0,
    CityMap1,
    CityMap2,
    CityMap3,
    CityMap4,
    GateFruit0,
    GateFruit1,
    QuayBird,
    Keel0,
    Keel1,
    Keel2,
    Keel3,
    Keel4,
    Keel5,
    Keel6,
    Keel7,
    Keel8,
    Keel9,
    Keel10,
    Keel11,
    Keel12,
    Reef0,
    Reef1,
    Reef2,
    Reef3,
    Reef4,
    Reef5,
    Reef6,
    Reef7,
    Reef8,
    LungOne,
    LungTwo,
    LungThree,
    SwiftAwake,
    SwiftHigh,
    TideSun0,
    TideSun1,
    TideSun2,
    TideMoon0,
    TideMoon1,
    TideMoon2,
    // The three independent pawls in the royal mews.
    MewsHoist,
    MewsSaddle,
    MewsLoft,
    // Append the two pass latches so earlier saves keep their ordinals.
    SnowShoe,
    SnowCable,
    BrineRam,
    SteamRam,
    // The storm wing, the pilgrims' entrance and the last guest of the observatory.
    PilgrimGate,
    DarkSun,
    DarkMoon,
    DarkStar,
    ObscuraOpen,
    RoseWon,
    VaneCord,
    VaneHook,
    GaleVane,
    SimurghFallen,
    SunCradle,
    GrottoLamp,
    /// The Hanging Rain: three gates without a handle and three fights.
    RainLamp,
    RainCord,
    RainHook,
    ScreeWon,
    FernWon,
    MantisFallen,
    CityGate,
    CordWest,
    CordEast,
    StreetSealed,
    StreetWon,
    CourtSealed,
    CourtWon,
    CityClayOne,
    CityClayTwo,
    CityClayThree,
    JaguarSealed,
    JaguarFallen,
    CourtRing,
    PlazaWon,
    ForumWon,
    YardWon,
    BastionWon,
    MeadowWon,
    HallWon,
}
impl Flag {
    pub const ALL: [Flag; 521] = [
        Flag::ClearingWon,
        Flag::WestSeal,
        Flag::EastSeal,
        Flag::DoorOpen,
        Flag::AlcoveOpen,
        Flag::PlatesHeld,
        Flag::PuzzleSolved,
        Flag::GuardSealed,
        Flag::GuardWon,
        Flag::ArenaSealed,
        Flag::BossWon,
        Flag::RelicTaken,
        Flag::TilesOpen,
        Flag::ClockOpen,
        Flag::ClockRuns,
        Flag::ClockWon,
        Flag::TilesSun,
        Flag::ClockSun,
        Flag::HighSun,
        Flag::RootsOpen,
        Flag::RootsSealed,
        Flag::RootsWon,
        Flag::SeedTaken,
        Flag::HighFlow,
        Flag::DeepFlow,
        Flag::Flow,
        Flag::TreeSealed,
        Flag::TreeWon,
        Flag::StoreChain,
        Flag::TowerChain,
        Flag::GardenOpen,
        Flag::GardenChain,
        Flag::ArsenalOpen,
        Flag::WharfWon,
        Flag::BoatDocked,
        Flag::ClockStopped,
        Flag::ChapelOpen,
        Flag::ShipReady,
        Flag::TideBell,
        Flag::ThirdPage,
        Flag::PinTaken,
        Flag::SluiceOpen,
        Flag::CraneWest,
        Flag::CraneEast,
        Flag::FoundryOpen,
        Flag::TowEye,
        Flag::SailRaised,
        Flag::VaneFree,
        Flag::ChoirOpen,
        Flag::ChainLowered,
        Flag::SandStep,
        Flag::Turned,
        Flag::Shadow,
        Flag::JarOne,
        Flag::JarTwo,
        Flag::JarThree,
        Flag::Balance,
        Flag::Drain,
        Flag::Lid,
        Flag::SandBank,
        Flag::Niche,
        Flag::Oar,
        Flag::OarRested,
        Flag::DartOne,
        Flag::DartTwo,
        Flag::WadiWon,
        Flag::SphinxWon,
        Flag::LotusWon,
        Flag::ZenithWon,
        Flag::BasinWon,
        Flag::FloodWon,
        Flag::TerraceWon,
        Flag::PyramidWon,
        Flag::SouthLotus,
        Flag::NorthLotus,
        Flag::SledFree,
        Flag::RayAligned,
        Flag::Weir,
        Flag::Sluice,
        Flag::Tension,
        Flag::ScreenOff,
        Flag::Cable,
        Flag::Reed,
        Flag::ForkSet,
        Flag::Filled,
        Flag::Perch,
        Flag::Beat,
        Flag::FarDrain,
        Flag::NearStop,
        Flag::Pawl,
        Flag::BronzeSeed,
        Flag::Trunk,
        Flag::BellRope,
        Flag::Stove,
        Flag::Cloth,
        Flag::Heat,
        Flag::Vent,
        Flag::Trap,
        Flag::Flue,
        Flag::LowBaffle,
        Flag::HighBaffle,
        Flag::Thaw,
        Flag::WindDrive,
        Flag::Ladder,
        Flag::BellStop,
        Flag::EngravedChime,
        Flag::CanalPaddle,
        Flag::FlourGate,
        Flag::Mill,
        Flag::WheelPath,
        Flag::Duct,
        Flag::Inlet,
        Flag::Outlet,
        Flag::Fan,
        Flag::WindPath,
        Flag::Vine,
        Flag::Basket,
        Flag::GardenRoot,
        Flag::Service,
        Flag::ArchivePower,
        Flag::AllWards,
        Flag::Brake,
        Flag::Globe,
        Flag::Wave,
        Flag::LeafStone,
        Flag::NamesLift,
        Flag::Sleeve,
        Flag::WellCap,
        Flag::CitySeal,
        Flag::TipBridge,
        Flag::LampGrate,
        Flag::PumpDrain,
        Flag::Ratchet,
        Flag::RailUp,
        Flag::InspectMirror,
        Flag::ShortRail,
        Flag::BellTest,
        Flag::Dispatch,
        Flag::HandBrake,
        Flag::LoadAshore,
        Flag::CableLoop,
        Flag::JawLift,
        Flag::SafetyCatch,
        Flag::CopperStamp,
        Flag::YardFork,
        Flag::YardTub,
        Flag::Pumice,
        Flag::SaltFlap,
        Flag::HeaderTank,
        Flag::HammerLock,
        Flag::RibCart,
        Flag::RibReady,
        Flag::RibSocket,
        Flag::MiddleSpout,
        Flag::GlassCast,
        Flag::SprayShield,
        Flag::SeaValve,
        Flag::VentOpen,
        Flag::ArrestCar,
        Flag::BlackLens,
        Flag::TransitStep,
        Flag::CloudScreen,
        Flag::MirrorDrain,
        Flag::CrescentRail,
        Flag::MoonAligned,
        Flag::IrisLeaf,
        Flag::LowerPrism,
        Flag::BeamReady,
        Flag::StarAperture,
        Flag::HorizonRay,
        Flag::StarDisk,
        Flag::TrackShoe,
        Flag::BirdAligned,
        Flag::Astrolabe,
        Flag::JarVent,
        Flag::BathShutter,
        Flag::Towline,
        Flag::Diversion,
        Flag::FerryRudder,
        Flag::SchoolBell,
        Flag::ReserveFeed,
        Flag::VentClosed,
        Flag::MarketClosed,
        Flag::ArchFeed,
        Flag::AirLock,
        Flag::TailPin,
        Flag::PearlWeight,
        Flag::BeaconLatch,
        Flag::Compass,
        Flag::GuardSeat,
        Flag::StagPanel,
        Flag::ChoirStep,
        Flag::ShieldCrypt,
        Flag::WestHalf,
        Flag::BoarScreen,
        Flag::SpearRack,
        Flag::Belfry,
        Flag::EastHalf,
        Flag::BothWings,
        Flag::LinkWings,
        Flag::DeckWest,
        Flag::DeckEast,
        Flag::DeckNorth,
        Flag::BenchOne,
        Flag::RatchetDoor,
        Flag::BenchTwo,
        Flag::FalconPerch,
        Flag::IvoryRook,
        Flag::CrownCentre,
        Flag::CrownEast,
        Flag::BandCentre,
        Flag::BandEast,
        Flag::BaseCentre,
        Flag::BaseEast,
        Flag::HungCrown,
        Flag::HungBand,
        Flag::HungBase,
        Flag::SmallEighth,
        Flag::SmallQuarter,
        Flag::SmallHalf,
        Flag::BlueEighth,
        Flag::BlueQuarter,
        Flag::BlueHalf,
        Flag::RedEighth,
        Flag::RedQuarter,
        Flag::RedHalf,
        Flag::FlameQuarter,
        Flag::FlameHalf,
        Flag::AshQuarter,
        Flag::AshHalf,
        Flag::CoilQuarter,
        Flag::CoilHalf,
        Flag::HearthQuarter,
        Flag::HearthHalf,
        Flag::SilkOne,
        Flag::SilkTwo,
        Flag::SilkThree,
        Flag::SilkFour,
        Flag::SilkFive,
        Flag::SilkSix,
        Flag::HotOne,
        Flag::HotTwo,
        Flag::HotFour,
        Flag::HotEight,
        Flag::ColdOne,
        Flag::ColdTwo,
        Flag::ColdFour,
        Flag::ColdEight,
        Flag::BellRankOne,
        Flag::BellRankTwo,
        Flag::BellRankFour,
        Flag::BellRankEight,
        Flag::BellRankSixteen,
        Flag::ShoalBit0,
        Flag::ShoalBit1,
        Flag::ShoalBit2,
        Flag::ShoalBit3,
        Flag::ShoalBit4,
        Flag::ShoalBit5,
        Flag::ShoalBit6,
        Flag::ShoalBit7,
        Flag::ShoalBit8,
        Flag::ShoalBit9,
        Flag::ShoalBit10,
        Flag::ShoalBit11,
        Flag::ShoalBit12,
        Flag::ShoalBit13,
        Flag::ShoalBit14,
        Flag::ShoalBit15,
        Flag::LessonBit0,
        Flag::LessonBit1,
        Flag::LessonBit2,
        Flag::KeelBit0,
        Flag::KeelBit1,
        Flag::KeelBit2,
        Flag::KeelBit3,
        Flag::LampBit0,
        Flag::LampBit1,
        Flag::LampBit2,
        Flag::LampBit3,
        Flag::LampBit4,
        Flag::LampBit5,
        Flag::AssayBit0,
        Flag::AssayBit1,
        Flag::AssayBit2,
        Flag::AssayBit3,
        Flag::AssayBit4,
        Flag::StencilBit0,
        Flag::StencilBit1,
        Flag::StencilBit2,
        Flag::StencilBit3,
        Flag::StencilBit4,
        Flag::StencilBit5,
        Flag::StencilBit6,
        Flag::ShuntBit0,
        Flag::ShuntBit1,
        Flag::ShuntBit2,
        Flag::ShuntBit3,
        Flag::ShuntBit4,
        Flag::ShuntBit5,
        Flag::ShuntBit6,
        Flag::ShuntBit7,
        Flag::SignalBit0,
        Flag::SignalBit1,
        Flag::SignalBit2,
        Flag::BoilerBit0,
        Flag::BoilerBit1,
        Flag::BoilerBit2,
        Flag::BoilerBit3,
        Flag::BoilerBit4,
        Flag::BoilerBit5,
        Flag::PosternBit0,
        Flag::PosternBit1,
        Flag::PosternBit2,
        Flag::PosternBit3,
        Flag::PosternBit4,
        Flag::RookBit0,
        Flag::RookBit1,
        Flag::RookBit2,
        Flag::RookBit3,
        Flag::RookBit4,
        Flag::RookBit5,
        Flag::RookBit6,
        Flag::AntlerBit0,
        Flag::AntlerBit1,
        Flag::AntlerBit2,
        Flag::AntlerBit3,
        Flag::AntlerBit4,
        Flag::TuskBit0,
        Flag::TuskBit1,
        Flag::TuskBit2,
        Flag::TuskBit3,
        Flag::TuskBit4,
        Flag::RoseBit0,
        Flag::RoseBit1,
        Flag::RoseBit2,
        Flag::RoseBit3,
        Flag::RoseBit4,
        Flag::RoseBit5,
        Flag::RoseBit6,
        Flag::RoseBit7,
        Flag::PikeBit0,
        Flag::PikeBit1,
        Flag::PikeBit2,
        Flag::PikeBit3,
        Flag::PikeBit4,
        Flag::KnellBit0,
        Flag::KnellBit1,
        Flag::KnellBit2,
        Flag::HawkBit0,
        Flag::HawkBit1,
        Flag::HawkBit2,
        Flag::RookCrown,
        Flag::MoonBit0,
        Flag::MoonBit1,
        Flag::MoonBit2,
        Flag::CoalVeil0,
        Flag::CoalVeil1,
        Flag::CoalVeil2,
        Flag::CoalVeil3,
        Flag::SpumeVeil0,
        Flag::SpumeVeil1,
        Flag::SpumeVeil2,
        Flag::SpumeVeil3,
        Flag::SpumeVeil4,
        Flag::SaltLevel0,
        Flag::SaltLevel1,
        Flag::SaltLevel2,
        Flag::SaltLevel3,
        Flag::SaltLevel4,
        Flag::SteamLevel0,
        Flag::SteamLevel1,
        Flag::SteamLevel2,
        Flag::SteamLevel3,
        Flag::SteamLevel4,
        Flag::YokeStop0,
        Flag::YokeStop1,
        Flag::YokeStop2,
        Flag::YokeStop3,
        Flag::YokeStop4,
        Flag::YokeStop5,
        Flag::CrookTurn0,
        Flag::CrookTurn1,
        Flag::CrookTurn2,
        Flag::CrookTurn3,
        Flag::CrookTurn4,
        Flag::CrookTurn5,
        Flag::CrookTurn6,
        Flag::CrookTurn7,
        Flag::BrakeRing0,
        Flag::BrakeRing1,
        Flag::BrakeRing2,
        Flag::BrakeRing3,
        Flag::BrakeRing4,
        Flag::FirstPour,
        Flag::SecondPour,
        Flag::OuterSpout,
        Flag::EvenHead,
        Flag::ThirdPour,
        Flag::DyeLath0,
        Flag::DyeLath1,
        Flag::DyeLath2,
        Flag::DyeLath3,
        Flag::DyeLath4,
        Flag::DyeLath5,
        Flag::DyeLath6,
        Flag::LockLath0,
        Flag::LockLath1,
        Flag::LockLath2,
        Flag::LockLath3,
        Flag::LockLath4,
        Flag::LockLath5,
        Flag::LockLath6,
        Flag::LockLath7,
        Flag::LockLath8,
        Flag::LockLath9,
        Flag::Slack0,
        Flag::Slack1,
        Flag::Reed0,
        Flag::Reed1,
        Flag::Reed2,
        Flag::Reed3,
        Flag::Reed4,
        Flag::Reed5,
        Flag::Reed6,
        Flag::Orchard0,
        Flag::Orchard1,
        Flag::Orchard2,
        Flag::Orchard3,
        Flag::Orchard4,
        Flag::WellStone0,
        Flag::WellStone1,
        Flag::WellStone2,
        Flag::WellStone3,
        Flag::WellStone4,
        Flag::WellStone5,
        Flag::CityMap0,
        Flag::CityMap1,
        Flag::CityMap2,
        Flag::CityMap3,
        Flag::CityMap4,
        Flag::GateFruit0,
        Flag::GateFruit1,
        Flag::QuayBird,
        Flag::Keel0,
        Flag::Keel1,
        Flag::Keel2,
        Flag::Keel3,
        Flag::Keel4,
        Flag::Keel5,
        Flag::Keel6,
        Flag::Keel7,
        Flag::Keel8,
        Flag::Keel9,
        Flag::Keel10,
        Flag::Keel11,
        Flag::Keel12,
        Flag::Reef0,
        Flag::Reef1,
        Flag::Reef2,
        Flag::Reef3,
        Flag::Reef4,
        Flag::Reef5,
        Flag::Reef6,
        Flag::Reef7,
        Flag::Reef8,
        Flag::LungOne,
        Flag::LungTwo,
        Flag::LungThree,
        Flag::SwiftAwake,
        Flag::SwiftHigh,
        Flag::TideSun0,
        Flag::TideSun1,
        Flag::TideSun2,
        Flag::TideMoon0,
        Flag::TideMoon1,
        Flag::TideMoon2,
        Flag::MewsHoist,
        Flag::MewsSaddle,
        Flag::MewsLoft,
        Flag::SnowShoe,
        Flag::SnowCable,
        Flag::BrineRam,
        Flag::SteamRam,
        Flag::PilgrimGate,
        Flag::DarkSun,
        Flag::DarkMoon,
        Flag::DarkStar,
        Flag::ObscuraOpen,
        Flag::RoseWon,
        Flag::VaneCord,
        Flag::VaneHook,
        Flag::GaleVane,
        Flag::SimurghFallen,
        Flag::SunCradle,
        Flag::GrottoLamp,
        Flag::RainLamp,
        Flag::RainCord,
        Flag::RainHook,
        Flag::ScreeWon,
        Flag::FernWon,
        Flag::MantisFallen,
        Flag::CityGate,
        Flag::CordWest,
        Flag::CordEast,
        Flag::StreetSealed,
        Flag::StreetWon,
        Flag::CourtSealed,
        Flag::CourtWon,
        Flag::CityClayOne,
        Flag::CityClayTwo,
        Flag::CityClayThree,
        Flag::JaguarSealed,
        Flag::JaguarFallen,
        Flag::CourtRing,
        Flag::PlazaWon,
        Flag::ForumWon,
        Flag::YardWon,
        Flag::BastionWon,
        Flag::MeadowWon,
        Flag::HallWon,
    ];
    pub fn of(chapter: Chapter) -> impl Iterator<Item = Flag> {
        Self::ALL.into_iter().filter(move |f| *f == Flag::RelicTaken || f.chapter() == chapter)
    }
    fn chapter(self) -> Chapter {
        match self {
            f if f <= Flag::RelicTaken => Chapter::Prologue,
            f if f <= Flag::TreeWon => Chapter::Court,
            f if f <= Flag::ChainLowered => Chapter::Harbour,
            f if f <= Flag::RayAligned => Chapter::Necropolis,
            f if f <= Flag::Trunk => Chapter::Canopy,
            f if f <= Flag::EngravedChime => Chapter::Pass,
            f if f <= Flag::CitySeal => Chapter::Roots,
            f if f <= Flag::YardTub => Chapter::Mine,
            f if f <= Flag::BlackLens => Chapter::Basalt,
            f if f <= Flag::Astrolabe => Chapter::Orrery,
            f if f <= Flag::Compass => Chapter::Lagoon,
            f if f <= Flag::IvoryRook => Chapter::Keep,
            f if f <= Flag::RedHalf => Chapter::Necropolis,
            f if f <= Flag::BellRankSixteen => Chapter::Pass,
            f if f <= Flag::LampBit5 => Chapter::Lagoon,
            f if f <= Flag::BoilerBit5 => Chapter::Mine,
            f if f <= Flag::MoonBit2 => Chapter::Keep,
            f if f <= Flag::ThirdPour => Chapter::Basalt,
            f if f <= Flag::GateFruit1 => Chapter::Roots,
            Flag::MewsHoist | Flag::MewsSaddle | Flag::MewsLoft => Chapter::Keep,
            Flag::SnowShoe | Flag::SnowCable => Chapter::Pass,
            Flag::BrineRam | Flag::SteamRam => Chapter::Basalt,
            f if f >= Flag::CityGate => Chapter::Roots,
            f if f >= Flag::RainLamp => Chapter::Canopy,
            f if f >= Flag::PilgrimGate => Chapter::Orrery,
            _ => Chapter::Harbour,
        }
    }
    pub fn done_by(self) -> u32 {
        match self {
            Flag::Reef0 | Flag::Reef1 | Flag::Reef2 | Flag::Reef3
                | Flag::Reef4 | Flag::Reef5 | Flag::Reef6 | Flag::Reef7
                | Flag::Reef8 => u32::MAX,
            Flag::LungOne | Flag::LungTwo | Flag::LungThree => u32::MAX,
            Flag::SwiftAwake | Flag::SwiftHigh => u32::MAX,
            Flag::TideSun0 | Flag::TideSun1 | Flag::TideSun2 | Flag::TideMoon0
                | Flag::TideMoon1 | Flag::TideMoon2 => u32::MAX,
            Flag::QuayBird | Flag::Keel0 | Flag::Keel1 | Flag::Keel2 | Flag::Keel3 | Flag::Keel4
                | Flag::Keel5 | Flag::Keel6 | Flag::Keel7 | Flag::Keel8 | Flag::Keel9 | Flag::Keel10
                | Flag::Keel11 | Flag::Keel12 => u32::MAX,
            Flag::DyeLath0 | Flag::DyeLath1 | Flag::DyeLath2 | Flag::DyeLath3 | Flag::DyeLath4 | Flag::DyeLath5 | Flag::DyeLath6
                | Flag::LockLath0 | Flag::LockLath1 | Flag::LockLath2 | Flag::LockLath3 | Flag::LockLath4 | Flag::LockLath5 | Flag::LockLath6 | Flag::LockLath7 | Flag::LockLath8 | Flag::LockLath9
                | Flag::Slack0 | Flag::Slack1
                | Flag::Reed0 | Flag::Reed1 | Flag::Reed2 | Flag::Reed3 | Flag::Reed4 | Flag::Reed5 | Flag::Reed6
                | Flag::Orchard0 | Flag::Orchard1 | Flag::Orchard2 | Flag::Orchard3 | Flag::Orchard4
                | Flag::WellStone0 | Flag::WellStone1 | Flag::WellStone2 | Flag::WellStone3 | Flag::WellStone4 | Flag::WellStone5
                | Flag::CityMap0 | Flag::CityMap1 | Flag::CityMap2 | Flag::CityMap3 | Flag::CityMap4
                | Flag::GateFruit0 | Flag::GateFruit1 => u32::MAX,
            Flag::CoalVeil0 | Flag::CoalVeil1 | Flag::CoalVeil2 | Flag::CoalVeil3
                | Flag::SpumeVeil0 | Flag::SpumeVeil1 | Flag::SpumeVeil2 | Flag::SpumeVeil3 | Flag::SpumeVeil4
                | Flag::SaltLevel0 | Flag::SaltLevel1 | Flag::SaltLevel2 | Flag::SaltLevel3 | Flag::SaltLevel4
                | Flag::SteamLevel0 | Flag::SteamLevel1 | Flag::SteamLevel2 | Flag::SteamLevel3 | Flag::SteamLevel4
                | Flag::YokeStop0 | Flag::YokeStop1 | Flag::YokeStop2 | Flag::YokeStop3 | Flag::YokeStop4 | Flag::YokeStop5
                | Flag::CrookTurn0 | Flag::CrookTurn1 | Flag::CrookTurn2 | Flag::CrookTurn3 | Flag::CrookTurn4 | Flag::CrookTurn5 | Flag::CrookTurn6 | Flag::CrookTurn7
                | Flag::BrakeRing0 | Flag::BrakeRing1 | Flag::BrakeRing2 | Flag::BrakeRing3 | Flag::BrakeRing4
                | Flag::FirstPour | Flag::SecondPour | Flag::OuterSpout | Flag::EvenHead | Flag::ThirdPour => u32::MAX,
            Flag::PosternBit0 | Flag::PosternBit1 | Flag::PosternBit2 | Flag::PosternBit3 | Flag::PosternBit4
                | Flag::RookBit0 | Flag::RookBit1 | Flag::RookBit2 | Flag::RookBit3 | Flag::RookBit4 | Flag::RookBit5 | Flag::RookBit6
                | Flag::AntlerBit0 | Flag::AntlerBit1 | Flag::AntlerBit2 | Flag::AntlerBit3 | Flag::AntlerBit4
                | Flag::TuskBit0 | Flag::TuskBit1 | Flag::TuskBit2 | Flag::TuskBit3 | Flag::TuskBit4
                | Flag::RoseBit0 | Flag::RoseBit1 | Flag::RoseBit2 | Flag::RoseBit3 | Flag::RoseBit4 | Flag::RoseBit5 | Flag::RoseBit6 | Flag::RoseBit7
                | Flag::PikeBit0 | Flag::PikeBit1 | Flag::PikeBit2 | Flag::PikeBit3 | Flag::PikeBit4
                | Flag::KnellBit0 | Flag::KnellBit1 | Flag::KnellBit2
                | Flag::HawkBit0 | Flag::HawkBit1 | Flag::HawkBit2
                | Flag::RookCrown | Flag::MoonBit0 | Flag::MoonBit1 | Flag::MoonBit2 => u32::MAX,
            Flag::AssayBit0 | Flag::AssayBit1 | Flag::AssayBit2 | Flag::AssayBit3 | Flag::AssayBit4
                | Flag::StencilBit0 | Flag::StencilBit1 | Flag::StencilBit2 | Flag::StencilBit3 | Flag::StencilBit4 | Flag::StencilBit5 | Flag::StencilBit6
                | Flag::ShuntBit0 | Flag::ShuntBit1 | Flag::ShuntBit2 | Flag::ShuntBit3 | Flag::ShuntBit4 | Flag::ShuntBit5 | Flag::ShuntBit6 | Flag::ShuntBit7
                | Flag::SignalBit0 | Flag::SignalBit1 | Flag::SignalBit2
                | Flag::BoilerBit0 | Flag::BoilerBit1 | Flag::BoilerBit2 | Flag::BoilerBit3 | Flag::BoilerBit4 | Flag::BoilerBit5 => u32::MAX,
            Flag::ShoalBit0 | Flag::ShoalBit1 | Flag::ShoalBit2 | Flag::ShoalBit3 | Flag::ShoalBit4 | Flag::ShoalBit5 | Flag::ShoalBit6 | Flag::ShoalBit7 | Flag::ShoalBit8 | Flag::ShoalBit9 | Flag::ShoalBit10 | Flag::ShoalBit11 | Flag::ShoalBit12 | Flag::ShoalBit13 | Flag::ShoalBit14 | Flag::ShoalBit15
                | Flag::LessonBit0 | Flag::LessonBit1 | Flag::LessonBit2
                | Flag::KeelBit0 | Flag::KeelBit1 | Flag::KeelBit2 | Flag::KeelBit3
                | Flag::LampBit0 | Flag::LampBit1 | Flag::LampBit2 | Flag::LampBit3 | Flag::LampBit4 | Flag::LampBit5 => u32::MAX,
            Flag::FlameQuarter | Flag::FlameHalf | Flag::AshQuarter | Flag::AshHalf | Flag::CoilQuarter | Flag::CoilHalf | Flag::HearthQuarter | Flag::HearthHalf
                | Flag::SilkOne | Flag::SilkTwo | Flag::SilkThree | Flag::SilkFour | Flag::SilkFive | Flag::SilkSix
                | Flag::HotOne | Flag::HotTwo | Flag::HotFour | Flag::HotEight | Flag::ColdOne | Flag::ColdTwo | Flag::ColdFour | Flag::ColdEight
                | Flag::BellRankOne | Flag::BellRankTwo | Flag::BellRankFour | Flag::BellRankEight | Flag::BellRankSixteen => u32::MAX,
            Flag::MewsHoist | Flag::MewsSaddle | Flag::MewsLoft => u32::MAX,
            Flag::SnowShoe | Flag::SnowCable => u32::MAX,
            Flag::BrineRam | Flag::SteamRam => u32::MAX,
            Flag::PilgrimGate | Flag::DarkSun | Flag::DarkMoon | Flag::DarkStar | Flag::ObscuraOpen | Flag::RoseWon | Flag::VaneCord | Flag::VaneHook | Flag::GaleVane | Flag::SimurghFallen | Flag::SunCradle | Flag::GrottoLamp => u32::MAX,
            Flag::CityGate | Flag::CordWest | Flag::CordEast | Flag::StreetSealed | Flag::StreetWon | Flag::CourtSealed | Flag::CourtWon | Flag::CityClayOne | Flag::CityClayTwo | Flag::CityClayThree | Flag::JaguarSealed | Flag::JaguarFallen | Flag::CourtRing | Flag::PlazaWon | Flag::ForumWon | Flag::YardWon | Flag::BastionWon | Flag::MeadowWon | Flag::HallWon => u32::MAX,
            Flag::GuardSeat | Flag::StagPanel | Flag::ChoirStep | Flag::ShieldCrypt | Flag::WestHalf | Flag::BoarScreen | Flag::SpearRack | Flag::Belfry | Flag::EastHalf | Flag::BothWings | Flag::LinkWings | Flag::DeckWest | Flag::DeckEast | Flag::DeckNorth | Flag::BenchOne | Flag::RatchetDoor | Flag::BenchTwo | Flag::FalconPerch | Flag::IvoryRook => u32::MAX,
            Flag::JarVent | Flag::BathShutter | Flag::Towline | Flag::Diversion | Flag::FerryRudder | Flag::SchoolBell | Flag::ReserveFeed | Flag::VentClosed | Flag::MarketClosed | Flag::ArchFeed | Flag::AirLock | Flag::TailPin | Flag::PearlWeight | Flag::BeaconLatch | Flag::Compass => u32::MAX,
            Flag::TransitStep | Flag::CloudScreen | Flag::MirrorDrain | Flag::CrescentRail | Flag::MoonAligned | Flag::IrisLeaf | Flag::LowerPrism | Flag::BeamReady | Flag::StarAperture | Flag::HorizonRay | Flag::StarDisk | Flag::TrackShoe | Flag::BirdAligned | Flag::Astrolabe => u32::MAX,
            Flag::Pumice | Flag::SaltFlap | Flag::HeaderTank | Flag::HammerLock | Flag::RibCart | Flag::RibReady | Flag::RibSocket | Flag::MiddleSpout | Flag::GlassCast | Flag::SprayShield | Flag::SeaValve | Flag::VentOpen | Flag::ArrestCar | Flag::BlackLens => u32::MAX,
            Flag::TipBridge | Flag::LampGrate | Flag::PumpDrain | Flag::Ratchet | Flag::RailUp | Flag::InspectMirror | Flag::ShortRail | Flag::BellTest | Flag::Dispatch | Flag::HandBrake | Flag::LoadAshore | Flag::CableLoop | Flag::JawLift | Flag::SafetyCatch | Flag::CopperStamp | Flag::YardFork | Flag::YardTub => u32::MAX,
            Flag::CanalPaddle | Flag::FlourGate | Flag::Mill | Flag::WheelPath | Flag::Duct | Flag::Inlet | Flag::Outlet | Flag::Fan | Flag::WindPath | Flag::Vine | Flag::Basket | Flag::GardenRoot | Flag::Service | Flag::ArchivePower | Flag::AllWards | Flag::Brake | Flag::Globe | Flag::Wave | Flag::LeafStone | Flag::NamesLift | Flag::Sleeve | Flag::WellCap | Flag::CitySeal => u32::MAX,
            Flag::BellRope | Flag::Stove | Flag::Cloth | Flag::Heat | Flag::Vent | Flag::Trap | Flag::Flue | Flag::LowBaffle | Flag::HighBaffle | Flag::Thaw | Flag::WindDrive | Flag::Ladder | Flag::BellStop | Flag::EngravedChime => u32::MAX,
            Flag::Weir | Flag::Sluice | Flag::Tension | Flag::ScreenOff | Flag::Cable | Flag::Reed | Flag::ForkSet | Flag::Filled | Flag::Perch | Flag::Beat | Flag::FarDrain | Flag::NearStop | Flag::Pawl | Flag::BronzeSeed | Flag::Trunk | Flag::RainLamp | Flag::RainCord | Flag::RainHook | Flag::ScreeWon | Flag::FernWon | Flag::MantisFallen => u32::MAX,
            Flag::TowEye | Flag::SailRaised | Flag::VaneFree | Flag::ChoirOpen | Flag::ChainLowered => u32::MAX,
            Flag::SledFree | Flag::RayAligned => u32::MAX,
            Flag::CrownCentre | Flag::CrownEast | Flag::BandCentre | Flag::BandEast | Flag::BaseCentre | Flag::BaseEast
                | Flag::HungCrown | Flag::HungBand | Flag::HungBase | Flag::SmallEighth | Flag::SmallQuarter | Flag::SmallHalf
                | Flag::BlueEighth | Flag::BlueQuarter | Flag::BlueHalf | Flag::RedEighth | Flag::RedQuarter | Flag::RedHalf => u32::MAX,
            Flag::ClearingWon => 4,
            Flag::WestSeal | Flag::EastSeal | Flag::DoorOpen => 5,
            Flag::AlcoveOpen | Flag::PlatesHeld | Flag::PuzzleSolved => 6,
            Flag::GuardSealed | Flag::GuardWon => 7,
            Flag::ArenaSealed | Flag::BossWon => 10,
            Flag::RelicTaken => u32::MAX,
            Flag::TilesOpen => 2,
            Flag::ClockOpen => 3,
            Flag::ClockRuns => u32::MAX,
            Flag::ClockWon | Flag::TilesSun | Flag::ClockSun | Flag::HighSun | Flag::RootsOpen => 5,
            Flag::RootsSealed | Flag::RootsWon => 6,
            Flag::SeedTaken => 7,
            Flag::HighFlow => 9,
            Flag::DeepFlow | Flag::Flow => 10,
            Flag::TreeSealed | Flag::TreeWon => 11,
            Flag::BoatDocked => 4,
            Flag::TowerChain => 5,
            Flag::SluiceOpen | Flag::CraneWest | Flag::CraneEast | Flag::FoundryOpen => 7,
            Flag::StoreChain | Flag::ClockStopped | Flag::PinTaken => 7,
            Flag::TideBell | Flag::ThirdPage | Flag::ChapelOpen => u32::MAX,
            Flag::ShipReady => 9,
            Flag::GardenOpen | Flag::GardenChain | Flag::ArsenalOpen => 7,
            Flag::WharfWon => 9,
            Flag::WadiWon | Flag::SphinxWon => 2,
            Flag::LotusWon | Flag::ZenithWon | Flag::SouthLotus | Flag::NorthLotus => 4,
            Flag::BasinWon | Flag::FloodWon => 6,
            Flag::TerraceWon | Flag::PyramidWon => 7,
            Flag::SandStep => 1,
            Flag::DartOne | Flag::DartTwo => 3,
            Flag::Turned | Flag::Shadow => 4,
            Flag::Balance | Flag::JarOne | Flag::JarThree => 5,
            Flag::Drain => 6,
            Flag::Lid => 7,
            Flag::JarTwo | Flag::SandBank | Flag::Niche | Flag::Oar | Flag::OarRested => u32::MAX,
        }
    }
    /// Work on one seal is not lost on the way to the other.
    ///
    /// Nothing that was achieved in the court is ever lost: its parts have no order.
    pub fn outlives_a_fall(self) -> bool {
        matches!(self, Flag::WestSeal | Flag::EastSeal | Flag::DoorOpen) || self > Flag::RelicTaken && !matches!(self, Flag::ClockRuns | Flag::RootsSealed | Flag::TreeSealed | Flag::StreetSealed | Flag::CourtSealed | Flag::JaguarSealed)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Aabb {
    pub lo: Vec3,
    pub hi: Vec3,
}
impl Aabb {
    pub fn new(a: Vec3, b: Vec3) -> Self {
        Self { lo: a.min(b), hi: a.max(b) }
    }
    pub fn around(c: Vec3, half: Vec3) -> Self {
        Self { lo: c - half, hi: c + half }
    }
    pub fn has(&self, p: Vec3) -> bool {
        p.cmpge(self.lo).all() && p.cmple(self.hi).all()
    }
    pub fn distance(&self, p: Vec3) -> f32 {
        (p - p.clamp(self.lo, self.hi)).length()
    }
    pub fn grow(&mut self, p: Vec3) {
        self.lo = self.lo.min(p);
        self.hi = self.hi.max(p);
    }
    pub const EMPTY: Aabb = Aabb { lo: Vec3::MAX, hi: Vec3::MIN };
}

/// Door or gate that slides by `travel` when its condition holds.
#[derive(Clone, Copy, Debug)]
pub struct Gate {
    pub model: usize,
    pub col: usize,
    pub pos: Vec3,
    pub travel: Vec3,
    pub open_when: Option<Flag>,
    pub shut_when: Option<Flag>,
    pub secs: f32,
}
/// Platform that travels between two points forever.
/// What feeds a conduit.
#[derive(Clone, Copy, Debug)]
pub enum Power {
    Plate(usize),
    Flag(Flag),
}
/// Channel or emblem of light: asleep or running.
#[derive(Clone, Debug)]
pub struct Conduit {
    pub models: [usize; 2],
    pub at: Vec3,
    /// Sparks run along it while it is lit.
    pub path: Vec<Vec3>,
    pub power: Power,
}
#[derive(Clone, Copy, Debug)]
pub struct Mover {
    pub requires: Option<Flag>,
    pub model: usize,
    pub col: usize,
    pub a: Vec3,
    pub b: Vec3,
    /// Seconds for a full round trip, waits included.
    pub period: f32,
    pub phase: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct PlateDef {
    pub pos: Vec3,
    pub half: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct BlockDef {
    pub home: Vec3,
    pub half: Vec3,
    pub col: usize,
}
#[derive(Clone, Copy, Debug)]
pub struct LeverDef {
    pub usable: u32,
    pub sets: Flag,
    /// The lever only works once this holds.
    pub needs: Option<Flag>,
    /// What it sets lasts this long, unless the second flag has made it last.
    pub runs: Option<(f32, Flag)>,
}
/// Slab that breaks away under her feet and comes back later.
#[derive(Clone, Copy, Debug)]
pub struct TileDef {
    pub model: usize,
    pub col: usize,
    /// Middle of its top.
    pub pos: Vec3,
    pub half: f32,
}
/// Patch of the floor where spikes come out to a beat.
#[derive(Clone, Copy, Debug)]
pub struct SpikesDef {
    pub model: usize,
    pub pos: Vec3,
    pub half: Vec2,
    pub period: f32,
    pub phase: f32,
}
/// What the pieces of a level do to each other.
#[derive(Clone, Debug, Default)]
pub struct Rules {
    /// Once all of these hold, so does the last one.
    pub joins: Vec<(Vec<Flag>, Flag)>,
    /// Set while blocks rest on all plates, and for good once the second one holds.
    pub plates: Option<(Flag, Option<Flag>)>,
    /// Wakes the relic.
    pub relic: Option<Flag>,
    /// Wakes the seed, and what taking it sets.
    pub seed: Option<(Flag, Flag)>,
    /// i18n key; empty where nobody says what to do.
    pub objective: &'static str,
}
#[derive(Clone, Copy, Debug)]
pub struct Item {
    pub kind: Pickup,
    pub pos: Vec3,
}
#[derive(Clone, Copy, Debug)]
pub enum Action {
    Say(&'static str),
    Hint(&'static str),
    Objective(&'static str),
    Checkpoint(u32),
    /// Calls the guardians of a zone.
    Wake(u32),
}
#[derive(Clone, Copy, Debug)]
pub struct TriggerDef {
    pub zone: Aabb,
    pub act: Action,
    pub stage: u32,
    pub needs: Option<Flag>,
}
/// Fight: entering `zone` wakes the waves one after another; the last one sets `won`.
#[derive(Clone, Debug)]
pub struct Encounter {
    pub zone: Aabb,
    pub waves: Vec<u32>,
    pub seals: Option<Flag>,
    pub won: Flag,
}

/// How the player gets from one point of the main route to the next. Checked by the tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    Walk,
    Drop,
    Jump,
    /// Jump from the floor and hang from a ledge.
    Grab,
    Shimmy,
    /// Jump between ledges.
    Hop,
    /// Climb on top from a ledge.
    Mantle,
    Vines,
    Swing,
    Pole,
    Ride,
}
#[derive(Clone, Copy, Debug)]
pub struct Leg {
    pub how: Move,
    pub from: Vec3,
    pub to: Vec3,
}

/// Area of the ground that must stay free of grass.
#[derive(Clone, Copy, Debug)]
pub struct Footprint {
    pub center: Vec2,
    pub half: Vec2,
    pub yaw: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Fire {
    pub pos: Vec3,
    pub size: f32,
    pub color: Vec3,
    /// Brightness of the light it casts.
    pub light: f32,
}

/// Steps that are drawn but not solid: she walks on a ramp through them, and only her feet know the treads.
#[derive(Clone, Copy, Debug)]
pub struct Flight {
    pub x: (f32, f32),
    /// Foot and head as (z, y).
    pub from: Vec2,
    pub to: Vec2,
    pub steps: usize,
    /// It climbs along X instead: then x and z change places in the two fields above.
    pub along_x: bool,
}
impl Flight {
    /// Height of the tread at `p`, which lies close to the ramp.
    pub fn tread(&self, p: Vec3) -> Option<f32> {
        let way = self.to - self.from;
        let (across, along) = if self.along_x { (p.z, p.x) } else { (p.x, p.z) };
        let t = (along - self.from.x) / way.x;
        if across < self.x.0 || across > self.x.1 || !(0.0..1.0).contains(&t) {
            return None;
        }
        let y = self.from.y + way.y * ((t * self.steps as f32).floor() + 1.0) / self.steps as f32;
        ((y - p.y).abs() < 1.2 * way.y / self.steps as f32).then_some(y)
    }
}

#[derive(Default)]
pub struct Level {
    pub chapter: Chapter,
    pub rules: Rules,
    pub tiles: Vec<TileDef>,
    pub spikes: Vec<SpikesDef>,
    pub chunks: Vec<Chunk>,
    pub models: Vec<Model>,
    pub lawns: Vec<(Area, Lawn)>,
    pub thickets: Vec<(Area, Thicket)>,
    /// Colliders that are bare hillside, where her hands find nothing to hold.
    pub slopes: Vec<usize>,
    pub colliders: Vec<Collider>,
    /// Steps whose collider is a ramp.
    pub flights: Vec<Flight>,
    pub ledges: Vec<Ledge>,
    pub walls: Vec<ClimbWall>,
    pub grapples: Vec<GrapplePoint>,
    pub poles: Vec<Pole>,
    pub usables: Vec<Usable>,
    pub spawns: Vec<Spawn>,
    /// Index in `spawns` and duty of the guardians on watch.
    pub watches: Vec<(usize, Watch)>,
    pub checkpoints: Vec<Checkpoint>,
    pub camera_hints: Vec<CameraHint>,
    pub gates: Vec<Gate>,
    pub movers: Vec<Mover>,
    pub plates: Vec<PlateDef>,
    pub blocks: Vec<BlockDef>,
    /// Optional pawls, one per independent rail. Stored in block/plate order.
    pub block_pawls: Vec<Flag>,
    /// Solids that stop pushed blocks.
    pub block_walls: Vec<Aabb>,
    /// Rectangles where the centre of a block may be.
    pub block_zones: Vec<Aabb>,
    pub levers: Vec<LeverDef>,
    pub items: Vec<Item>,
    /// What answers to shots, to the hook and to light.
    pub marks: Vec<crate::world::marks::Mark>,
    pub item_locks: BTreeMap<usize,Flag>,
    pub drum: Option<super::keep::Drum>,
    pub(crate) shoal: Option<super::lagoon::Port>,
    pub instruments: Option<super::orrery::Instruments>,
    pub(crate) loft: Option<super::pass::Loft>,
    pub(crate) garden: Option<super::canopy::Garden>,
    pub molds: Option<super::basalt::Molds>,
    pub wards: Option<super::roots::Wards>,
    pub stock: Option<super::mine::Stock>,
    pub(crate) house: Option<Box<super::home::House>>,
    pub well: Option<(usize,usize)>,
    pub triggers: Vec<TriggerDef>,
    pub encounters: Vec<Encounter>,
    /// Fights that only begin once something is done, by their number.
    pub fight_locks: BTreeMap<usize, Flag>,
    pub conduits: Vec<Conduit>,
    /// Foliage mesh in local space and the twig it grows from in the Court.
    pub tree_crowns: Vec<(usize, Vec3)>,
    pub fires: Vec<Fire>,
    /// Steady lights: crystals, murals, shafts.
    pub lamps: Vec<PointLight>,
    pub waterfalls: Vec<Waterfall>,
    pub shafts: Vec<(Vec3, Vec3, f32)>,
    pub route: Vec<Leg>,
    pub boss: (Vec3, f32),
    /// Feet of up to six pillars of the boss arena that it can break. They are drawn and made solid without anything else in the level.
    pub pillars: Vec<Vec3>,
    pub figures: Vec<super::necropolis::Figure>,
    pub rigging: Vec<super::harbour::Rigging>,
    pub pools: Vec<Aabb>,
    pub rotors: Vec<super::heights::Rotor>,
    pub(crate) wares: super::wares::Wares,
    pub breakables: Vec<crate::world::breakables::Breakable>,
    /// What moves when it is pushed, and what holds it, see `loose.rs`.
    pub loose: Vec<crate::world::loose::Loose>,
    pub ties: Vec<crate::world::loose::Tie>,
    pub(crate) trinkets: super::trinkets::Trinkets,
}

const CELL: f32 = 32.0;
/// Least distance between two visible faces that overlap and look the same way.
pub const PROUD: f32 = 0.025;
/// How much lower than the floor the stone around the paving is.
pub const KERB: f32 = 0.04;
/// How much lower than the floors that rest on it level ground is: below their kerbs too.
pub const SUNK: f32 = KERB + PROUD;

/// Fills a `Level`. `area` and `stage` apply to whatever is added next.
#[derive(Default)]
pub struct Builder {
    pub level: Level,
    pub area: Area,
    /// Checkpoint the current section belongs to.
    pub stage: u32,
    /// 0..1: how much of the wind is kept from the cloth that is added next.
    pub shelter: f32,
    pub footprints: Vec<Footprint>,
    /// Lawns so far, for the ground they lie on.
    pub lawns: Vec<Island>,
    cells: BTreeMap<(Area, i32, i32), Model>,
    here: Vec3,
}

impl Builder {
    /// Triangles so far, in place and in models: to look up where the cost is.
    #[cfg(test)]
    pub fn weight(&self) -> [usize; 2] {
        let of = |m: &Model| m.values().map(|g| g.idx.len() / 3).sum::<usize>();
        [self.cells.values().map(of).sum(), self.level.models.iter().map(of).sum()]
    }
    /// Buffer of the chunk that contains `at`.
    pub fn buf(&mut self, mat: Mat, at: Vec3) -> &mut Buf {
        // What is only seen from afar comes in larger pieces.
        let cell = if self.area == Area::Vista { CELL * 2.0 } else { CELL };
        let key = (self.area, (at.x / cell).floor() as i32, (at.z / cell).floor() as i32);
        buf(self.cells.entry(key).or_default(), mat)
    }
    /// Goes once more over all corners built of `mat` so far.
    pub fn revise(&mut self, mat: Mat, mut f: impl FnMut(&mut Vertex)) {
        self.cells.values_mut().filter_map(|m| m.get_mut(&mat)).for_each(|g| g.verts.iter_mut().for_each(&mut f));
    }
    pub fn stone(&self) -> Mat {
        if self.area.indoors() { Mat::StoneDeep } else { Mat::Stone }
    }
    pub fn paving(&self) -> Mat {
        if self.area.indoors() { Mat::PavingDeep } else { Mat::Paving }
    }

    pub fn finish(mut self) -> Level {
        for ((area, ..), mut model) in std::mem::take(&mut self.cells) {
            // Static foliage at home (cypresses, irises, lilies and rushes)
            // uses its own colours. The grass shader reserves UV for blending
            // blades into the ground and thinning the lawn in the distance.
            if self.level.chapter == Chapter::Home && let Some(plants) = model.get_mut(&Mat::Grass) {
                for v in &mut plants.verts { v.uv = [0.; 2]; }
            }
            // Nothing green grows on the rocks of the desert.
            if matches!(self.level.chapter, Chapter::Court | Chapter::Necropolis) {
                for v in model.get_mut(&Mat::Rock).into_iter().flat_map(|g| &mut g.verts) {
                    v.color[1] = v.color[1].min((v.color[0] as f32 * 0.94) as u8);
                }
            }
            self.level.chunks.push(Chunk { area, model });
        }
        self.level
    }

    /// One flat patch. Depth in metres is carried in UV.x, as on terrain.
    /// Add a pool separately for swimming. Distant sea and fountains can be visual only.
    pub fn water_rect(&mut self, lo: Vec2, hi: Vec2, y: f32, depth: f32) {
        let p = [vec3(lo.x, y, hi.y), vec3(hi.x, y, hi.y), vec3(hi.x, y, lo.y), vec3(lo.x, y, lo.y)];
        self.buf(Mat::Water, (p[0] + p[2]) * 0.5).quad(p, Vec3::Y, [[depth, 0.0]; 4], [1.0; 4]);
    }

    // ---------- Solids ----------
    /// Invisible collision box between two corners.
    pub fn hull(&mut self, lo: Vec3, hi: Vec3, surface: Surface) -> usize {
        self.hull_at(Frame3::at((lo + hi) * 0.5), (hi - lo).abs() * 0.5, surface)
    }
    pub fn hull_at(&mut self, f: Frame3, half: Vec3, surface: Surface) -> usize {
        self.footprints.push(Footprint {
            center: vec2(f.at.x, f.at.z),
            half: vec2(half.x, half.z),
            yaw: f.rot.to_euler(glam::EulerRot::YXZ).0,
            y: f.at.y + half.y,
        });
        self.level.colliders.push(Collider { shape: Shape::Box { center: f.at, half, rot: f.rot }, surface });
        self.level.colliders.len() - 1
    }
    pub fn mesh_hull(&mut self, b: &Buf, surface: Surface) -> usize {
        let verts = b.verts.iter().map(|v| v.pos.into()).collect();
        self.level.colliders.push(Collider { shape: Shape::Mesh { verts, idx: b.idx.clone() }, surface });
        self.level.colliders.len() - 1
    }
    /// Visible box between two corners, without collision.
    pub fn show(&mut self, mat: Mat, lo: Vec3, hi: Vec3) {
        self.show_tinted(mat, lo, hi, Vec3::ONE);
    }
    pub fn show_tinted(&mut self, mat: Mat, lo: Vec3, hi: Vec3, tint: Vec3) {
        let (c, half) = ((lo + hi) * 0.5, (hi - lo).abs() * 0.5);
        self.show_at(mat, Frame3::at(c), half, tint);
    }
    pub fn show_at(&mut self, mat: Mat, f: Frame3, half: Vec3, tint: Vec3) {
        let bevel = (half.min_element() * 0.22).min(0.09);
        let b = self.buf(mat, f.at);
        (b.tint, b.ground_shade) = (tint, if half.y > 1.0 { 0.2 } else { 0.05 });
        b.bevel_box(f, half, bevel);
        (b.tint, b.ground_shade) = (Vec3::ONE, 0.0);
    }
    /// Visible and solid box between two corners.
    pub fn solid(&mut self, mat: Mat, lo: Vec3, hi: Vec3) -> usize {
        self.show(mat, lo, hi);
        self.hull(lo, hi, Surface::Stone)
    }
    pub fn solid_at(&mut self, mat: Mat, f: Frame3, half: Vec3) -> usize {
        self.show_at(mat, f, half, Vec3::ONE);
        self.hull_at(f, half, Surface::Stone)
    }
    /// Visible slab topped with paving stones and a pale kerb.
    pub fn floor(&mut self, lo: Vec3, hi: Vec3) -> usize {
        let (stone, paving) = (self.stone(), self.paving());
        self.show(stone, lo, hi - Vec3::Y * KERB);
        let top = vec3(lo.x + 0.25, hi.y - 0.06, lo.z + 0.25);
        self.show(paving, top, vec3(hi.x - 0.25, hi.y, hi.z - 0.25));
        self.hull(lo, hi, Surface::Stone)
    }
    /// Stone right under a ledge: as high as the ledge to the feet, lower than its trim to the eye.
    pub fn lip(&mut self, lo: Vec3, hi: Vec3, tint: Vec3) {
        self.show_tinted(self.stone(), lo, hi - Vec3::Y * KERB, tint);
        self.hull(lo, hi, Surface::Stone);
    }
    pub fn column(&mut self, base: Vec3, h: f32, r: f32) {
        let mat = self.stone();
        let b = self.buf(mat, base);
        b.ground_shade = 0.25;
        b.column(base, h, r);
        b.ground_shade = 0.0;
        self.ring(base + Vec3::Y * (h - r * 1.05), r * 1.02, 0.16);
        self.hull(base - vec3(r, 0.0, r), base + vec3(r, h, r), Surface::Stone);
    }
    /// Gold ring around a column.
    pub fn ring(&mut self, at: Vec3, r: f32, h: f32) {
        let p = [(r, 0.0), (r + h * 0.5, h * 0.25), (r + h * 0.5, h * 0.75), (r, h)];
        self.buf(Mat::Gold, at).lathe(Frame3::at(at), &p, 20, true);
    }

    // ---------- Traversal ----------
    /// Grabbable edge with the pale trim that marks every ledge of the game. `a`-`b` is the exact edge.
    pub fn ledge(&mut self, a: Vec3, b: Vec3, normal: Vec3, top: bool) -> usize {
        self.add_ledge(a, b, normal, top, false, None)
    }
    pub fn slippery_ledge(&mut self, a: Vec3, b: Vec3, normal: Vec3) -> usize {
        self.add_ledge(a, b, normal, false, true, None)
    }
    pub fn add_ledge(&mut self, a: Vec3, b: Vec3, normal: Vec3, top: bool, slippery: bool, col: Option<usize>) -> usize {
        let model = trim(a, b, normal, slippery, self.stone());
        for (mat, g) in &model {
            self.buf(*mat, (a + b) * 0.5).append(g, Mat4::IDENTITY);
        }
        let col = col.map(|c| crate::world::physics::ColId(c as u32));
        self.level.ledges.push(Ledge { a, b, normal, top, slippery, col });
        self.level.ledges.len() - 1
    }
    /// Stone shelf sticking `out` metres from a wall, with a ledge along its front edge. `a`-`b` is the edge.
    pub fn shelf(&mut self, a: Vec3, b: Vec3, normal: Vec3, slippery: bool) {
        let out = 0.3;
        let mat = self.stone();
        let (lo, hi) = (a.min(b), a.max(b));
        let back = -normal * out;
        let lo2 = lo.min(lo + back) - Vec3::Y * 0.42;
        let hi2 = hi.max(hi + back);
        let tint = if slippery { vec3(0.72, 0.86, 0.9) } else { Vec3::ONE };
        self.lip(lo2, hi2, tint);
        // Corbels underneath give the shelf a reason to stay up.
        let len = (b - a).length();
        let n = ((len / 1.6).round() as i32).max(1);
        for k in 0..n {
            let p = a.lerp(b, (k as f32 + 0.5) / n as f32) - normal * (out * 0.55) - Vec3::Y * 0.56;
            self.show(mat, p - Vec3::splat(0.14), p + Vec3::splat(0.14));
        }
        self.add_ledge(a, b, normal, false, slippery, None);
    }
    /// Wall covered in vines. `center` lies on the wall surface.
    pub fn vines(&mut self, center: Vec3, normal: Vec3, half_w: f32, half_h: f32, top_exit: bool) {
        self.level.walls.push(ClimbWall { center, normal, half_w, half_h, top_exit });
        let b = self.buf(Mat::Vine, center);
        crate::world::terrain::vine_curtain(b, center, normal, half_w, half_h);
    }
    /// Horizontal bar to swing from, held by two brackets.
    pub fn pole(&mut self, a: Vec3, b: Vec3) {
        self.level.poles.push(Pole { a, b });
        self.buf(Mat::Trim, a).tube(&[a, b], 0.055, 0.055, 10);
        for p in [a, b] {
            let f = Frame3 { at: p, rot: Quat::from_rotation_arc(Vec3::Y, (b - a).normalize()) };
            self.buf(Mat::Gold, p).cylinder(Frame3 { at: f.p(-Vec3::Y * 0.09), ..f }, 0.13, 0.13, 0.18, 12);
        }
    }
    /// Ring to hook the grapple on, hanging from `anchor`.
    pub fn grapple(&mut self, pos: Vec3, rope: f32, anchor: Vec3) {
        self.grapple_facing(pos, rope, anchor, Vec3::Z);
    }
    /// Same, for a crossing along `dir`.
    pub fn grapple_facing(&mut self, pos: Vec3, rope: f32, anchor: Vec3, dir: Vec3) {
        let side = Vec3::Y.cross(dir);
        self.level.grapples.push(GrapplePoint { pos, rope });
        self.buf(Mat::Gold, pos).tube(&[anchor, pos + Vec3::Y * 0.42], 0.05, 0.05, 8);
        let circle = |r: f32| -> Vec<Vec3> {
            (0..=20)
                .map(|k| {
                    let a = k as f32 / 20.0 * std::f32::consts::TAU;
                    pos + side * a.cos() * r + Vec3::Y * a.sin() * r
                })
                .collect()
        };
        self.buf(Mat::Gold, pos).tube(&circle(0.42), 0.075, 0.075, 8);
        self.buf(Mat::Glow, pos).tube(&circle(0.3), 0.035, 0.035, 6);
    }

    // ---------- Gameplay ----------
    pub fn checkpoint(&mut self, pos: Vec3, yaw: f32) {
        let zone = Aabb::new(pos + vec3(-6.0, -1.5, -2.2), pos + vec3(6.0, 4.0, 2.6));
        self.checkpoint_after(pos, yaw, zone, None);
    }
    /// Checkpoint reached anywhere in `zone`, once `needs` is set.
    pub fn checkpoint_after(&mut self, pos: Vec3, yaw: f32, zone: Aabb, needs: Option<Flag>) {
        let id = self.level.checkpoints.len() as u32;
        self.stage = id;
        self.level.checkpoints.push(Checkpoint { id, pos, yaw });
        if id > 0 {
            self.trigger_after(zone, Action::Checkpoint(id), needs);
        }
    }
    pub fn trigger(&mut self, zone: Aabb, act: Action) {
        self.trigger_after(zone, act, None);
    }
    pub fn trigger_after(&mut self, zone: Aabb, act: Action, needs: Option<Flag>) {
        let stage = self.stage;
        self.level.triggers.push(TriggerDef { zone, act, stage, needs });
    }
    /// Trigger within `r` metres of a point.
    pub fn near(&mut self, at: Vec3, r: f32, act: Action) {
        self.trigger(Aabb::new(at - vec3(r, 1.5, r), at + vec3(r, 4.0, r)), act);
    }
    pub fn spawn(&mut self, kind: SpawnKind, pos: Vec3, yaw: f32, zone: u32) {
        self.level.spawns.push(Spawn { kind, pos, yaw, zone });
    }
    /// Guardian on watch: it does not know about her until it sees or hears her.
    pub fn sentry(&mut self, kind: SpawnKind, pos: Vec3, zone: u32, watch: Watch) {
        let (Watch::Round(a, _) | Watch::Post(a, _)) = watch;
        self.level.watches.push((self.level.spawns.len(), watch));
        self.spawn(kind, pos, dir_yaw(a - pos), zone);
    }
    pub fn usable(&mut self, kind: UseKind, pos: Vec3, facing: Vec3, enabled: bool) -> u32 {
        let id = self.level.usables.len() as u32;
        self.level.usables.push(Usable { id, kind, pos, facing, enabled });
        id
    }
    pub fn item(&mut self, kind: Pickup, pos: Vec3) {
        self.level.items.push(Item { kind, pos });
    }
    /// Row of gems from `a` to `b`; the arc shows how high to jump.
    pub fn gems(&mut self, a: Vec3, b: Vec3, n: usize, arc: f32) {
        for k in 0..n {
            let t = if n > 1 { k as f32 / (n - 1) as f32 } else { 0.5 };
            self.item(Pickup::Gem, a.lerp(b, t) + Vec3::Y * (0.75 + arc * 4.0 * t * (1.0 - t)));
        }
    }
    pub fn leg(&mut self, how: Move, from: Vec3, to: Vec3) {
        self.level.route.push(Leg { how, from, to });
    }
    /// Continues the route from where the last leg ended.
    pub fn go(&mut self, how: Move, to: Vec3) {
        let from = self.here;
        self.leg(how, from, to);
        self.here = to;
    }
    pub fn start_route(&mut self, at: Vec3) {
        self.here = at;
    }
    pub fn model(&mut self, m: Model) -> usize {
        self.level.models.push(m);
        self.level.models.len() - 1
    }
}

/// Worn course of the wall's own stone along a ledge: whoever looks at the building finds it, nothing points at it. It stands `PROUD` of what it
/// crowns in front and at both ends, and the stone below ends lower than its top: faces in the same plane flicker.
pub fn trim(a: Vec3, b: Vec3, normal: Vec3, slippery: bool, mat: Mat) -> Model {
    let mut m = Model::new();
    let len = (b - a).length();
    let along = (b - a).normalize_or(Vec3::X);
    let rot = Quat::from_mat3(&glam::Mat3::from_cols(along, Vec3::Y, along.cross(Vec3::Y)));
    let g = buf(&mut m, mat);
    let n = ((len / 1.3).round() as i32).clamp(1, 12);
    let cell = (a * 4.0).as_ivec3();
    let joint = |k: i32| match k {
        0 => -PROUD,
        k if k == n => len + PROUD,
        k => len * (k as f32 + (crate::world::terrain::hash(cell.x + k, cell.y, cell.z) - 0.5) * 0.5) / n as f32,
    };
    for k in 0..n {
        let (from, to) = (joint(k), joint(k + 1));
        let wear = |salt: i32| crate::world::terrain::hash(cell.x + k, cell.y + salt, cell.z);
        // Hands have polished it a little paler than the wall; damp ones are dark and mossy.
        let tone = 0.97 + wear(7) * 0.13;
        g.tint = if slippery { vec3(0.6, 0.78, 0.72) * tone } else { vec3(1.06, 1.03, 0.97) * tone };
        let (out, high) = (PROUD + wear(3) * 0.03, 0.13 + wear(5) * 0.05);
        let at = a + along * ((from + to) * 0.5) - normal * (0.09 - out * 0.5) - Vec3::Y * (high * 0.5);
        g.bevel_box(Frame3 { at, rot }, vec3((to - from) * 0.5, high * 0.5, 0.09 + out * 0.5), 0.025);
    }
    m
}
