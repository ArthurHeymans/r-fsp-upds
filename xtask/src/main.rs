use fsp2rust::{
    Component, Kind, Options, components, find_bsf, find_header, generate, generate_legacy_bsf,
};
use std::{
    collections::BTreeMap,
    env,
    error::Error,
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

struct CrateInfo {
    slug: String,
    pkg_name: String,
    rel_path: String,
    image_id: String,
    revision: u32,
    extended_revision: u16,
    x64: bool,
    modules: Vec<String>,
}

fn mod_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Legacy => "legacy",
        Kind::TempRam => "fspt",
        Kind::Memory => "fspm",
        Kind::Silicon => "fsps",
        Kind::Smm => "fspi",
        Kind::Other => "fspo",
    }
}

fn kebab(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::new();
    for (i, &ch) in chars.iter().enumerate() {
        let prev = i.checked_sub(1).map(|p| chars[p]);
        let next = chars.get(i + 1).copied();
        if !ch.is_ascii_alphanumeric() {
            if !out.ends_with('-') && !out.is_empty() {
                out.push('-');
            }
            continue;
        }
        let split = prev.is_some_and(|p| {
            (p.is_ascii_lowercase() && (ch.is_ascii_uppercase() || ch.is_ascii_digit()))
                || (p.is_ascii_uppercase()
                    && ch.is_ascii_uppercase()
                    && next.is_some_and(|n| n.is_ascii_lowercase()))
        });
        if split && !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
        out.push(ch.to_ascii_lowercase());
    }
    out.trim_matches('-').to_owned()
}

fn slug_for(rel: &str) -> String {
    let parts: Vec<&str> = rel.split('/').collect();
    let pkg = parts[0].strip_suffix("FspBinPkg").unwrap_or(parts[0]);
    let file = parts.last().copied().unwrap_or("");
    let stem = Path::new(file)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    let mut segments: Vec<String> = Vec::new();
    let pkg_k = kebab(pkg);
    // Walk middle directories, skipping generic ones like `FspBin` and `IoT` when redundant.
    let mid = &parts[1..parts.len().saturating_sub(1)];
    for &seg in mid {
        if seg.eq_ignore_ascii_case("FspBin") {
            continue;
        }
        if seg.eq_ignore_ascii_case("IoT") {
            if pkg.eq_ignore_ascii_case("RaptorLake") {
                segments.push("iot".into());
            }
            continue;
        }
        let k = kebab(seg);
        if k == "tgl-iot" {
            segments.push("iot".into());
            continue;
        }
        // Strip redundant package prefix when already present (e.g. RaptorLake/IoT/RaptorLakeS -> raptor-lake-iot-s).
        let k = if !segments.is_empty() {
            k.strip_prefix(&format!("{pkg_k}-"))
                .unwrap_or(&k)
                .to_owned()
        } else {
            k
        };
        if !k.is_empty() {
            segments.push(k);
        }
    }
    if segments.is_empty() {
        segments.push(pkg_k.clone());
    } else if !segments[0].starts_with(&pkg_k)
        && !matches!(
            segments[0].as_str(),
            "amston-lake" | "arizona-beach" | "twin-lake"
        )
    {
        segments.insert(0, pkg_k.clone());
    }
    // Distinguish FspDbg vs FspRel when both exist in the same package (e.g. Kaseyville).
    if stem.eq_ignore_ascii_case("FspDbg") {
        segments.push("dbg".into());
    } else if stem.eq_ignore_ascii_case("FspRel") && pkg.eq_ignore_ascii_case("Kaseyville") {
        segments.push("rel".into());
    }
    // Normalize common suffixes like `alder-lake-s` -> `alderlake-s`? Keep clean kebab.
    segments
        .into_iter()
        .map(|s| s.replace("secure-boot-enabled", "secureboot"))
        .collect::<Vec<_>>()
        .join("-")
}

fn firmware_files(root: &Path) -> Result<Vec<(String, PathBuf)>, Box<dyn Error>> {
    let out = Command::new("git")
        .args(["ls-files", "-z"])
        .current_dir(root)
        .output()?;
    if !out.status.success() {
        return Err(format!("git ls-files failed in {}", root.display()).into());
    }
    let mut files: Vec<_> = String::from_utf8(out.stdout)?
        .split('\0')
        .filter_map(|s| {
            let p = Path::new(s);
            let name = p.file_name()?.to_str()?.to_ascii_lowercase();
            let is_fsp = name.ends_with(".fd") || (name.ends_with(".bin") && name.contains("fsp"));
            is_fsp.then(|| (s.to_owned(), root.join(p)))
        })
        .collect();
    files.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(files)
}

fn git_head(root: &Path) -> Result<String, Box<dyn Error>> {
    let out = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(root)
        .output()?;
    if !out.status.success() {
        return Err("git rev-parse HEAD failed".into());
    }
    Ok(String::from_utf8(out.stdout)?.trim().to_owned())
}

fn generate_component(
    image: &Path,
    c: &Component<'_>,
) -> Result<Vec<(String, String)>, Box<dyn Error>> {
    let opts = Options::default();
    if let Some(header) = find_header(image, c.kind) {
        match generate(c, &header, opts) {
            Ok(g) => Ok(vec![(mod_name(c.kind).to_owned(), g.rust)]),
            Err(err)
                if c.kind == Kind::Silicon
                    && image.ends_with("AlderLakePS/Fsp.fd")
                    && err.to_string().contains("header UPD extent") =>
            {
                let p = image.parent().unwrap().with_file_name("AlderLakeP");
                let p_bytes = fs::read(p.join("Fsp.fd"))?;
                let mate = components(&p_bytes)?
                    .into_iter()
                    .find(|m| m.kind == Kind::Silicon)
                    .ok_or("AlderLakeP missing FSP-S")?;
                if mate.defaults != c.defaults {
                    return Err("AlderLakeP and AlderLakePS FSP-S defaults differ".into());
                }
                let g = generate(c, &p.join("Include/FspsUpd.h"), opts)?;
                Ok(vec![(mod_name(c.kind).to_owned(), g.rust)])
            }
            Err(err) => Err(format!("{} {:?}: {err}", image.display(), c.kind).into()),
        }
    } else if c.kind == Kind::Legacy {
        let bsf = find_bsf(image).ok_or_else(|| format!("missing BSF for {}", image.display()))?;
        let parts = generate_legacy_bsf(c, &bsf, opts)?;
        if parts.len() == 1 {
            Ok(vec![(
                "legacy".to_owned(),
                parts.into_iter().next().unwrap().rust,
            )])
        } else {
            Ok(parts
                .into_iter()
                .enumerate()
                .map(|(i, g)| (format!("legacy_{i}"), g.rust))
                .collect())
        }
    } else {
        Err(format!("missing header for {} {:?}", image.display(), c.kind).into())
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let fsp_root = PathBuf::from(
        env::args_os()
            .nth(1)
            .ok_or("usage: cargo run -p xtask -- /path/to/intel/FSP")?,
    );
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("missing workspace root")?;
    let crates_dir = repo_root.join("crates");
    if crates_dir.exists() {
        fs::remove_dir_all(&crates_dir)?;
    }
    fs::create_dir_all(&crates_dir)?;

    let fsp_commit = git_head(&fsp_root)?;
    let files = firmware_files(&fsp_root)?;
    let mut infos: Vec<CrateInfo> = Vec::new();
    let mut seen_slugs: BTreeMap<String, String> = BTreeMap::new();

    for (rel, path) in files {
        let slug = slug_for(&rel);
        if let Some(prev) = seen_slugs.insert(slug.clone(), rel.clone()) {
            return Err(format!("duplicate slug `{slug}` for `{prev}` and `{rel}`").into());
        }
        let bytes = fs::read(&path)?;
        let comps = components(&bytes)?;
        let pkg_name = format!("r-fsp-{slug}");
        let crate_dir = crates_dir.join(&slug);
        let src_dir = crate_dir.join("src");
        fs::create_dir_all(&src_dir)?;

        let mut mod_list = Vec::new();
        let mut uses_bitflags = false;
        let primary = comps
            .iter()
            .find(|c| c.kind == Kind::Memory)
            .unwrap_or(&comps[0]);
        let image_id = String::from_utf8_lossy(&primary.image_id)
            .trim_end_matches('\0')
            .to_owned();
        let revision = primary.revision;
        let extended_revision = primary.extended_revision;
        let x64 = primary.x64;

        for c in &comps {
            for (mname, rust) in generate_component(&path, c)? {
                if rust.contains("bitflags::") {
                    uses_bitflags = true;
                }
                fs::write(src_dir.join(format!("{mname}.rs")), rust)?;
                mod_list.push(mname);
            }
        }
        mod_list.sort();

        let arch = if x64 { "x64" } else { "ia32" };
        let mut lib_rs = format!(
            "//! Generated `no_std` Rust FSP UPD bindings for `{rel}`.\n//!\n//! - **ImageId**: `{image_id}`\n//! - **ImageRevision**: `{revision:#010x}`\n//! - **ExtendedImageRevision**: `{extended_revision:#06x}`\n//! - **Architecture**: `{arch}`\n//!\n//! Back to the [crate index](../index.html).\n\n#![no_std]\n#![allow(clippy::all)]\n\n"
        );
        for m in &mod_list {
            writeln!(lib_rs, "pub mod {m};")?;
        }
        fs::write(src_dir.join("lib.rs"), lib_rs)?;

        let mut cargo_toml = format!(
            "[package]\nname = {pkg_name:?}\nversion = \"0.1.0\"\nedition.workspace = true\nrust-version.workspace = true\nlicense.workspace = true\ndescription = \"Generated no_std Rust FSP UPD bindings for {rel} (ImageId={image_id}, Rev={revision:#010x}, ExtRev={extended_revision:#06x})\"\n\n[dependencies]\nzerocopy.workspace = true\n"
        );
        if uses_bitflags {
            cargo_toml.push_str("bitflags.workspace = true\n");
        }
        fs::write(crate_dir.join("Cargo.toml"), cargo_toml)?;

        infos.push(CrateInfo {
            slug,
            pkg_name,
            rel_path: rel,
            image_id,
            revision,
            extended_revision,
            x64,
            modules: mod_list,
        });
    }

    infos.sort_by(|a, b| a.slug.cmp(&b.slug));

    let mut workspace_toml =
        String::from("[workspace]\nresolver = \"3\"\nmembers = [\n    \"xtask\",\n");
    for info in &infos {
        writeln!(workspace_toml, "    \"crates/{}\",", info.slug)?;
    }
    workspace_toml.push_str(
        "]\n\n[workspace.package]\nedition = \"2024\"\nrust-version = \"1.85\"\nlicense = \"MIT OR BSD-2-Clause-Patent\"\n\n[workspace.dependencies]\nzerocopy = { version = \"0.8\", default-features = false, features = [\"derive\"] }\nbitflags = { version = \"2\", default-features = false }\n",
    );
    fs::write(repo_root.join("Cargo.toml"), workspace_toml)?;

    let mut readme = format!(
        "# r-fsp-upds\n\nPre-generated `no_std` Rust FSP UPD crates produced by [`fsp2rust`](https://github.com/ArthurHeymans/fsp2rust) from public [`intel/FSP`](https://github.com/intel/FSP) `master` (`{fsp_commit}`).\n\n- **Rustdoc**: <https://arthurheymans.github.io/r-fsp-upds/>\n\nEach crate exposes typed [`zerocopy`](https://crates.io/crates/zerocopy) UPD views (`bool`, open choice newtypes, `bitflags`, and UEFI PI `BootMode`) along with FSP identity constants (`IMAGE_ID`, `IMAGE_REVISION`, `EXTENDED_IMAGE_REVISION`, `SPEC_VERSION`, `X64`, `SIGNATURE`, `SIZE`) and `from_fsp_header` / `read_defaults` validation.\n\n## Usage\n\nDepend on the crate matching your target FSP binary from Git:\n\n```toml\n[dependencies]\nr-fsp-alder-lake-s = {{ git = \"https://github.com/ArthurHeymans/r-fsp-upds\" }}\n```\n\n```rust,ignore\nuse r_fsp_alder_lake_s::fspm::{{FspmUpd, FspmUpdArchBootMode, FspmUpdMemorySpdDataLen}};\n\nlet upd = FspmUpd::from_fsp_header(\n    &mut scratch,\n    fsp_info.image_id,\n    fsp_info.image_revision,\n    fsp_info.extended_image_revision,\n)?;\nupd.arch_boot_mode = FspmUpdArchBootMode::FullConfiguration;\nupd.memory_spd_data_len = FspmUpdMemorySpdDataLen::BYTES512;\nupd.dq_pins_interleaved = true;\n```\n\n## Regenerating\n\n```sh\ncargo run -p xtask -- /path/to/intel/FSP\ncargo check --workspace\n```\n\n## Generated crates ({})\n\n| Crate | Source FSP | ImageId | Revision | ExtRev | Arch | Modules |\n| --- | --- | --- | --- | --- | --- | --- |\n",
        infos.len()
    );
    for info in &infos {
        let arch = if info.x64 { "x64" } else { "ia32" };
        let mods = info.modules.join(", ");
        writeln!(
            readme,
            "| [`{}`](crates/{}) | `{}` | `{}` | `{:#010x}` | `{:#06x}` | {} | {} |",
            info.pkg_name,
            info.slug,
            info.rel_path,
            info.image_id,
            info.revision,
            info.extended_revision,
            arch,
            mods
        )?;
    }
    fs::write(repo_root.join("README.md"), readme)?;

    let docs_dir = repo_root.join("docs");
    fs::create_dir_all(&docs_dir)?;
    let mut rows = String::new();
    for info in &infos {
        let rust_crate = info.pkg_name.replace('-', "_");
        let arch = if info.x64 { "x64" } else { "ia32" };
        let mod_links: Vec<String> = info
            .modules
            .iter()
            .map(|m| format!("<a href=\"{rust_crate}/{m}/index.html\">{m}</a>"))
            .collect();
        writeln!(
            rows,
            "      <tr><td><a class=\"crate\" href=\"{rust_crate}/index.html\">{}</a></td><td>{}</td><td><code>{}</code></td><td><code>{:#010x}</code></td><td><code>{:#06x}</code></td><td><span class=\"badge {arch}\">{arch}</span></td><td class=\"src\"><code>{}</code></td></tr>",
            info.pkg_name,
            mod_links.join(" "),
            info.image_id,
            info.revision,
            info.extended_revision,
            info.rel_path,
        )?;
    }
    let short_commit = &fsp_commit[..12.min(fsp_commit.len())];
    let index_html = format!(
        r#"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>r-fsp-upds — Rust FSP UPD Documentation</title>
  <style>
    :root {{ color-scheme: light dark; --bg: #fff; --fg: #1f2328; --muted: #59636e; --border: #d1d9e0; --card: #f6f8fa; --link: #0969da; }}
    @media (prefers-color-scheme: dark) {{ :root {{ --bg: #0d1117; --fg: #e6edf3; --muted: #8b949e; --border: #30363d; --card: #161b22; --link: #58a6ff; }} }}
    * {{ box-sizing: border-box; }}
    body {{ margin: 0; font: 15px/1.5 -apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif; background: var(--bg); color: var(--fg); }}
    main {{ max-width: 1160px; margin: 0 auto; padding: 2rem 1.25rem 4rem; }}
    h1 {{ margin: 0 0 .35rem; font-size: 1.9rem; }}
    p.sub {{ margin: 0 0 1.25rem; color: var(--muted); }}
    a {{ color: var(--link); text-decoration: none; }}
    a:hover {{ text-decoration: underline; }}
    .toolbar {{ display: flex; gap: .75rem; align-items: center; margin-bottom: 1rem; flex-wrap: wrap; }}
    input[type="search"] {{ flex: 1; min-width: 240px; padding: .5rem .75rem; font: inherit; color: var(--fg); background: var(--card); border: 1px solid var(--border); border-radius: 6px; }}
    .meta {{ font-size: .88rem; color: var(--muted); }}
    table {{ width: 100%; border-collapse: collapse; font-size: .92rem; }}
    th, td {{ text-align: left; padding: .5rem .6rem; border-bottom: 1px solid var(--border); }}
    th {{ background: var(--card); position: sticky; top: 0; }}
    a.crate {{ font-weight: 600; font-family: ui-monospace, SFMono-Regular, Menlo, monospace; }}
    code {{ font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: .86em; }}
    .src {{ color: var(--muted); }}
    .badge {{ display: inline-block; padding: .1rem .4rem; border-radius: 4px; font-size: .8em; font-weight: 600; border: 1px solid var(--border); }}
    .badge.x64 {{ background: color-mix(in srgb, var(--link) 15%, transparent); }}
  </style>
</head>
<body>
  <main>
    <h1>r-fsp-upds</h1>
    <p class="sub">Pre-generated <code>no_std</code> Rust FSP UPD crates built with <a href="https://github.com/ArthurHeymans/fsp2rust">fsp2rust</a> from <a href="https://github.com/intel/FSP/tree/{fsp_commit}">intel/FSP</a> (<code>{short_commit}</code>). <a href="https://github.com/ArthurHeymans/r-fsp-upds">GitHub repository</a></p>
    <div class="toolbar">
      <input id="q" type="search" placeholder="Filter by SKU, ImageId, or path (e.g. alder-lake, panther, $PTLFSPE)..." autofocus>
      <span class="meta" id="count">{} crates</span>
    </div>
    <table>
      <thead>
        <tr><th>Crate</th><th>Modules</th><th>ImageId</th><th>Revision</th><th>ExtRev</th><th>Arch</th><th>Source FSP</th></tr>
      </thead>
      <tbody id="rows">
{rows}      </tbody>
    </table>
  </main>
  <script>
    const q = document.getElementById('q');
    const rows = Array.from(document.querySelectorAll('#rows tr'));
    const count = document.getElementById('count');
    q.addEventListener('input', () => {{
      const term = q.value.trim().toLowerCase();
      let shown = 0;
      for (const r of rows) {{
        const ok = !term || r.textContent.toLowerCase().includes(term);
        r.style.display = ok ? '' : 'none';
        if (ok) shown++;
      }}
      count.textContent = shown + ' crates';
    }});
  </script>
</body>
</html>
"#,
        infos.len()
    );
    fs::write(docs_dir.join("index.html"), index_html)?;

    println!(
        "Generated {} crates from intel/FSP {fsp_commit}.",
        infos.len()
    );
    Ok(())
}
