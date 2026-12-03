# r-fsp-upds

Pre-generated `no_std` Rust FSP UPD crates produced by [`fsp2rust`](https://github.com/ArthurHeymans/fsp2rust) from public [`intel/FSP`](https://github.com/intel/FSP) `master` (`71d01987995e7edf79b1c576162321a184726d92`).

- **Rustdoc**: <https://arthurheymans.github.io/r-fsp-upds/>

Each crate exposes typed [`zerocopy`](https://crates.io/crates/zerocopy) UPD views (`bool`, open choice newtypes, `bitflags`, and UEFI PI `BootMode`) along with FSP identity constants (`IMAGE_ID`, `IMAGE_REVISION`, `EXTENDED_IMAGE_REVISION`, `SPEC_VERSION`, `X64`, `SIGNATURE`, `SIZE`) and `from_fsp_header` / `read_defaults` validation.

## Usage

Depend on the crate matching your target FSP binary from Git:

```toml
[dependencies]
r-fsp-alder-lake-s = { git = "https://github.com/ArthurHeymans/r-fsp-upds" }
```

```rust,ignore
use r_fsp_alder_lake_s::fspm::{FspmUpd, FspmUpdArchBootMode, FspmUpdMemorySpdDataLen};

let upd = FspmUpd::from_fsp_header(
    &mut scratch,
    fsp_info.image_id,
    fsp_info.image_revision,
    fsp_info.extended_image_revision,
)?;
upd.arch_boot_mode = FspmUpdArchBootMode::FullConfiguration;
upd.memory_spd_data_len = FspmUpdMemorySpdDataLen::BYTES512;
upd.dq_pins_interleaved = true;
```

## Regenerating

```sh
cargo run -p xtask -- /path/to/intel/FSP
cargo check --workspace
```

## Generated crates (43)

| Crate | Source FSP | ImageId | Revision | ExtRev | Arch | Modules |
| --- | --- | --- | --- | --- | --- | --- |
| [`r-fsp-alder-lake-n`](crates/alder-lake-n) | `AlderLakeFspBinPkg/IoT/AlderLakeN/Fsp.fd` | `$TWLFSPE` | `0x0ce28a50` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-alder-lake-p`](crates/alder-lake-p) | `AlderLakeFspBinPkg/IoT/AlderLakeP/Fsp.fd` | `$RPLFSPE` | `0x0ce15640` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-alder-lake-ps`](crates/alder-lake-ps) | `AlderLakeFspBinPkg/IoT/AlderLakePS/Fsp.fd` | `$RPLFSPE` | `0x0ce15640` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-alder-lake-s`](crates/alder-lake-s) | `AlderLakeFspBinPkg/IoT/AlderLakeS/Fsp.fd` | `$RPLFSPE` | `0x0ce05640` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-amber-lake`](crates/amber-lake) | `AmberLakeFspBinPkg/Fsp.fd` | `$KBLFSP$` | `0x03070600` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-amston-lake`](crates/amston-lake) | `AlderLakeFspBinPkg/IoT/AmstonLake/Fsp.fd` | `$TWLFSPE` | `0x0ce28a50` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-apollo-lake`](crates/apollo-lake) | `ApolloLakeFspBinPkg/FspBin/Fsp.fd` | `$APLFSP$` | `0x01050300` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-arizona-beach`](crates/arizona-beach) | `AlderLakeFspBinPkg/IoT/ArizonaBeach/Fsp.fd` | `$ADLFSP$` | `0x0c019f40` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-arrow-lake-s`](crates/arrow-lake-s) | `ArrowLakeFspBinPkg/IoT/ArrowLakeS/Fsp.fd` | `$ARLFSPE` | `0x0de02750` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-arrow-lake-uh`](crates/arrow-lake-uh) | `ArrowLakeFspBinPkg/IoT/ArrowLakeUH/Fsp.fd` | `$MTLFSPE` | `0x0de02850` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-bartlett-lake`](crates/bartlett-lake) | `BartlettLakeFspBinPkg/IoT/FSP.fd` | `$RPLFSPE` | `0x0ce00220` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-birch-stream-ap`](crates/birch-stream-ap) | `BirchStreamFspBinPkg/ap/Fsp.fd` | `GNRSRFAP` | `0x02000142` | `0x0003` | ia32 | fspm, fsps, fspt |
| [`r-fsp-birch-stream-sp`](crates/birch-stream-sp) | `BirchStreamFspBinPkg/sp/Fsp.fd` | `GNRSRFSP` | `0x02000142` | `0x0003` | ia32 | fspm, fsps, fspt |
| [`r-fsp-braswell`](crates/braswell) | `BraswellFspBinPkg/FspBin/BSWFSP.fd` | `$BSWFSP$` | `0x01010800` | `0x0000` | ia32 | legacy |
| [`r-fsp-braswell-secureboot`](crates/braswell-secureboot) | `BraswellFspBinPkg/FspBin/SecureBootEnabled/BSWFSP.fd` | `BSWSBFSP` | `0x01010800` | `0x0000` | ia32 | legacy |
| [`r-fsp-cedar-island`](crates/cedar-island) | `CedarIslandFspBinPkg/Fsp.fd` | `$CPX-SP$` | `0x0402002a` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-coffee-lake`](crates/coffee-lake) | `CoffeeLakeFspBinPkg/Fsp.fd` | `$CFLFSP$` | `0x07007420` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-comet-lake-1`](crates/comet-lake-1) | `CometLakeFspBinPkg/CometLake1/Fsp.fd` | `$CMLFSP$` | `0x09007b20` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-comet-lake-2`](crates/comet-lake-2) | `CometLakeFspBinPkg/CometLake2/Fsp.fd` | `$CMLFSP$` | `0x09027b20` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-comet-lake-s`](crates/comet-lake-s) | `CometLakeFspBinPkg/CometLakeS/Fsp.fd` | `$CMLFSP$` | `0x09037b20` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-comet-lake-v`](crates/comet-lake-v) | `CometLakeFspBinPkg/CometLakeV/Fsp.fd` | `$CMLFSP$` | `0x09017b20` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-denverton-ns`](crates/denverton-ns) | `DenvertonNSFspBinPkg/FspBin/DenvertonNSFsp.fd` | `DNV-FSP0` | `0x00000111` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-eagle-stream`](crates/eagle-stream) | `EagleStreamFspBinPkg/Fsp.fd` | `$SPR-SP$` | `0x01010195` | `0x0003` | ia32 | fspm, fsps, fspt |
| [`r-fsp-elkhart-lake`](crates/elkhart-lake) | `ElkhartLakeFspBinPkg/FspBin/FSPRel.bin` | `$EHLFSP$` | `0x09083141` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-ice-lake`](crates/ice-lake) | `IceLakeFspBinPkg/Fsp.fd` | `$ICLFSP$` | `0x08005240` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-idaville-hcc`](crates/idaville-hcc) | `IdavilleFspBinPkg/Hcc/FspBin/FspRel.bin` | `ICXD-FSP` | `0x00002898` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-idaville-lcc`](crates/idaville-lcc) | `IdavilleFspBinPkg/Lcc/FspBin/FspRel.bin` | `ICXD-FSP` | `0x00002898` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-kabylake`](crates/kabylake) | `KabylakeFspBinPkg/Fsp.fd` | `$KBLFSP$` | `0x03070600` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-kaseyville-dbg`](crates/kaseyville-dbg) | `KaseyvilleFspBinPkg/FspBin/FspDbg.bin` | `SOC10NM0` | `0x02000106` | `0x0003` | ia32 | fspm, fsps, fspt |
| [`r-fsp-kaseyville-rel`](crates/kaseyville-rel) | `KaseyvilleFspBinPkg/FspBin/FspRel.bin` | `SOC10NM0` | `0x02000106` | `0x0003` | ia32 | fspm, fsps, fspt |
| [`r-fsp-meteor-lake`](crates/meteor-lake) | `MeteorLakeFspBinPkg/IoT/MeteorLake/Fsp.fd` | `$MTLFSPE` | `0x0de02850` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-panther-lake`](crates/panther-lake) | `PantherLakeFspBinPkg/IoT/PantherLake/Fsp.fd` | `$PTLFSPE` | `0x02112630` | `0xe032` | x64 | fspm, fsps, fspt |
| [`r-fsp-raptor-lake-client-p`](crates/raptor-lake-client-p) | `RaptorLakeFspBinPkg/Client/RaptorLakeP/Fsp.fd` | `$RPLFSP$` | `0x0c01c850` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-raptor-lake-client-s`](crates/raptor-lake-client-s) | `RaptorLakeFspBinPkg/Client/RaptorLakeS/Fsp.fd` | `$RPLFSP$` | `0x0c00c850` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-raptor-lake-iot-p`](crates/raptor-lake-iot-p) | `RaptorLakeFspBinPkg/IoT/RaptorLakeP/FSP.fd` | `$RPLFSPE` | `0x0ce10320` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-raptor-lake-iot-ps`](crates/raptor-lake-iot-ps) | `RaptorLakeFspBinPkg/IoT/RaptorLakePS/FSP.fd` | `$RPLFSPE` | `0x0ce10320` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-raptor-lake-iot-s`](crates/raptor-lake-iot-s) | `RaptorLakeFspBinPkg/IoT/RaptorLakeS/FSP.fd` | `$RPLFSPE` | `0x0ce00320` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-skylake`](crates/skylake) | `SkylakeFspBinPkg/FspBin/SkylakeFsp.fd` | `$SKLFSP$` | `0x02000000` | `0x0000` | ia32 | legacy |
| [`r-fsp-tiger-lake-client`](crates/tiger-lake-client) | `TigerLakeFspBinPkg/Client/Fsp.fd` | `$TGLFSP$` | `0x0a007e70` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-tiger-lake-iot`](crates/tiger-lake-iot) | `TigerLakeFspBinPkg/TGL_IOT/Fsp.fd` | `$ICLFSPE` | `0x0ae09000` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-twin-lake`](crates/twin-lake) | `AlderLakeFspBinPkg/IoT/TwinLake/Fsp.fd` | `$TWLFSPE` | `0x0ce28a50` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-whitley`](crates/whitley) | `WhitleyFspBinPkg/Fsp.fd` | `$ICX-SP$` | `0x0402002a` | `0x0000` | ia32 | fspm, fsps, fspt |
| [`r-fsp-wildcat-lake`](crates/wildcat-lake) | `WildcatLakeFspBinPkg/IoT/WildcatLake/Fsp.fd` | `$WCLFSPE` | `0x02112630` | `0xe031` | x64 | fspm, fsps, fspt |
