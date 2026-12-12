//! Cross-provider Agent Skills (`SKILL.md` / agentskills.io) discovery, persistence,
//! and quota-friendly progressive-disclosure prompt injection.

use crate::engine::{head_chars, home_dir};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use tempfile::NamedTempFile;

const MAX_SKILL_BYTES: u64 = 64 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub body: String,
    pub source: String,
    pub path: String,
    pub editable: bool,
}

pub fn skill_id_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^[A-Za-z0-9][A-Za-z0-9_-]{0,63}$").unwrap())
}

pub fn is_valid_skill_id(id: &str) -> bool {
    skill_id_regex().is_match(id)
}

pub fn slugify_skill_id(raw: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for ch in raw.trim().chars() {
        let mapped = match ch {
            'ğ' | 'Ğ' => 'g',
            'ü' | 'Ü' => 'u',
            'ş' | 'Ş' => 's',
            'ı' | 'İ' => 'i',
            'ö' | 'Ö' => 'o',
            'ç' | 'Ç' => 'c',
            c if c.is_ascii_alphanumeric() => c.to_ascii_lowercase(),
            '-' | '_' | ' ' | '.' | '/' => '-',
            _ => continue,
        };
        if mapped == '-' {
            if !out.is_empty() && !prev_dash {
                out.push('-');
                prev_dash = true;
            }
        } else {
            out.push(mapped);
            prev_dash = false;
        }
        if out.len() >= 60 {
            break;
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if is_valid_skill_id(&trimmed) {
        trimmed
    } else {
        "custom-skill".to_string()
    }
}

pub fn studai_skills_dir() -> PathBuf {
    home_dir().join(".studai").join("skills")
}

/// Parse standard `SKILL.md` with optional YAML frontmatter (`--- ... ---`).
pub fn parse_skill_md(raw: &str, fallback_id: &str) -> (String, String, String) {
    let clean = raw.strip_prefix('\u{feff}').unwrap_or(raw);
    let normalized = clean.replace("\r\n", "\n");
    let mut name = String::new();
    let mut description = String::new();
    let mut body = normalized.trim().to_string();

    if let Some(after_open) = normalized.strip_prefix("---\n") {
        if let Some(end_idx) = after_open.find("\n---") {
            let fm = &after_open[..end_idx];
            let rest_start = end_idx + 4;
            body = after_open[rest_start..].trim().to_string();
            for line in fm.lines() {
                let trimmed = line.trim();
                if let Some(val) = trimmed.strip_prefix("name:") {
                    name = unquote_yaml(val);
                } else if let Some(val) = trimmed.strip_prefix("description:") {
                    description = unquote_yaml(val);
                }
            }
        }
    }

    if name.is_empty() {
        name = fallback_id.to_string();
    }
    if description.is_empty() {
        description = body
            .lines()
            .map(str::trim)
            .find(|l| !l.is_empty() && !l.starts_with('#'))
            .map(|l| head_chars(l, 180))
            .unwrap_or_default();
    }

    (head_chars(&name, 80), head_chars(&description, 260), body)
}

fn unquote_yaml(raw: &str) -> String {
    let t = raw.trim();
    if (t.starts_with('"') && t.ends_with('"') && t.len() >= 2)
        || (t.starts_with('\'') && t.ends_with('\'') && t.len() >= 2)
    {
        t[1..t.len() - 1].trim().to_string()
    } else {
        t.to_string()
    }
}

fn quote_yaml(val: &str) -> String {
    let single_line = val.replace(['\r', '\n'], " ");
    let escaped = single_line.trim().replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{escaped}\"")
}

pub fn render_skill_md(name: &str, description: &str, body: &str) -> String {
    format!(
        "---\nname: {}\ndescription: {}\n---\n\n{}\n",
        quote_yaml(name),
        quote_yaml(description),
        body.trim()
    )
}

fn scan_skills_root(root: &Path, source: &str, editable: bool, out: &mut BTreeMap<String, SkillInfo>) {
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(folder_name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        let skill_file = path.join("SKILL.md");
        if !skill_file.is_file() {
            continue;
        }
        let Ok(meta) = fs::metadata(&skill_file) else {
            continue;
        };
        if meta.len() > MAX_SKILL_BYTES {
            continue;
        }
        let Ok(raw) = fs::read_to_string(&skill_file) else {
            continue;
        };
        let id = if is_valid_skill_id(folder_name) {
            folder_name.to_string()
        } else {
            slugify_skill_id(folder_name)
        };
        if out.contains_key(&id) {
            continue;
        }
        let (name, description, body) = parse_skill_md(&raw, &id);
        out.insert(
            id.clone(),
            SkillInfo {
                id,
                name,
                description,
                body,
                source: source.to_string(),
                path: skill_file.to_string_lossy().into_owned(),
                editable,
            },
        );
    }
}

pub fn discover_skills(project_dir: Option<&Path>) -> Vec<SkillInfo> {
    discover_skills_with_roots(&studai_skills_dir(), project_dir, &home_dir())
}

pub fn discover_skills_with_roots(
    studai_root: &Path,
    project_dir: Option<&Path>,
    home: &Path,
) -> Vec<SkillInfo> {
    let mut map: BTreeMap<String, SkillInfo> = BTreeMap::new();
    // 1. Studai's own editable cross-provider library takes priority.
    scan_skills_root(studai_root, "studai", true, &mut map);
    // 2. Active project skills (standard agentskills.io + Claude project path).
    if let Some(proj) = project_dir.filter(|p| p.is_dir()) {
        scan_skills_root(&proj.join(".agents").join("skills"), "project", false, &mut map);
        scan_skills_root(&proj.join(".claude").join("skills"), "project", false, &mut map);
    }
    // 3. Global skills installed in Codex, Antigravity, and Claude Code.
    scan_skills_root(&home.join(".agents").join("skills"), "Codex", false, &mut map);
    scan_skills_root(&home.join(".gemini").join("config").join("skills"), "Antigravity", false, &mut map);
    scan_skills_root(&home.join(".claude").join("skills"), "Claude Code", false, &mut map);

    map.into_values().collect()
}

pub fn save_studai_skill(
    id_raw: &str,
    name_raw: &str,
    desc_raw: &str,
    body_raw: &str,
) -> Result<SkillInfo, String> {
    save_studai_skill_in(&studai_skills_dir(), id_raw, name_raw, desc_raw, body_raw)
}

pub fn save_studai_skill_in(
    root: &Path,
    id_raw: &str,
    name_raw: &str,
    desc_raw: &str,
    body_raw: &str,
) -> Result<SkillInfo, String> {
    let id = if id_raw.trim().is_empty() {
        slugify_skill_id(name_raw)
    } else {
        id_raw.trim().to_string()
    };
    if !is_valid_skill_id(&id) {
        return Err("Skill kimliği yalnızca harf, rakam, '-' ve '_' içerebilir.".to_string());
    }
    let name = name_raw.trim();
    if name.is_empty() {
        return Err("Skill adı gir.".to_string());
    }
    let body = body_raw.trim();
    if body.is_empty() {
        return Err("Skill talimat içeriği (SKILL.md) boş olamaz.".to_string());
    }
    let description = if desc_raw.trim().is_empty() {
        body.lines()
            .map(str::trim)
            .find(|l| !l.is_empty() && !l.starts_with('#'))
            .map(|l| head_chars(l, 180))
            .unwrap_or_else(|| name.to_string())
    } else {
        head_chars(desc_raw.trim(), 260)
    };

    let skill_dir = root.join(&id);
    fs::create_dir_all(&skill_dir).map_err(|e| format!("Skill klasörü oluşturulamadı: {e}"))?;
    let target = skill_dir.join("SKILL.md");
    let rendered = render_skill_md(&head_chars(name, 80), &description, &head_chars(body, 24_000));

    let mut temp = NamedTempFile::new_in(&skill_dir)
        .map_err(|e| format!("Geçici skill dosyası açılamadı: {e}"))?;
    temp.write_all(rendered.as_bytes())
        .and_then(|_| temp.flush())
        .map_err(|e| format!("SKILL.md yazılamadı: {e}"))?;
    temp.persist(&target)
        .map_err(|e| format!("SKILL.md kaydedilemedi: {e}"))?;

    Ok(SkillInfo {
        id,
        name: head_chars(name, 80),
        description,
        body: head_chars(body, 24_000),
        source: "studai".to_string(),
        path: target.to_string_lossy().into_owned(),
        editable: true,
    })
}

pub fn delete_studai_skill(id: &str) -> Result<(), String> {
    delete_studai_skill_in(&studai_skills_dir(), id)
}

pub fn delete_studai_skill_in(root: &Path, id: &str) -> Result<(), String> {
    let clean = id.trim();
    if !is_valid_skill_id(clean) {
        return Err("Geçersiz skill kimliği.".to_string());
    }
    let dir = root.join(clean);
    if dir.is_dir() {
        fs::remove_dir_all(&dir).map_err(|e| format!("Skill silinemedi: {e}"))?;
    }
    Ok(())
}

/// Build a quota-friendly, provider-agnostic skill prompt block for a specialist worker.
/// Uses inline injection for compact skill sets and progressive disclosure (summary + path)
/// when assigned skills exceed the inline budget.
pub fn build_skill_prompt_section(
    selected_ids: &[String],
    catalog: &[SkillInfo],
    allow_write: bool,
) -> String {
    if selected_ids.is_empty() || catalog.is_empty() {
        return String::new();
    }
    let mut seen = HashSet::new();
    let matched: Vec<&SkillInfo> = selected_ids
        .iter()
        .filter(|id| seen.insert((*id).as_str()))
        .filter_map(|id| catalog.iter().find(|s| s.id == *id))
        .collect();
    if matched.is_empty() {
        return String::new();
    }

    let total_chars: usize = matched.iter().map(|s| s.body.chars().count()).sum();
    let inline_budget = 3600usize;
    let per_skill_cap = if total_chars <= inline_budget {
        inline_budget
    } else {
        (inline_budget / matched.len()).clamp(450, 1400)
    };

    let mut sections = Vec::with_capacity(matched.len());
    for skill in matched {
        let body_len = skill.body.chars().count();
        let snippet = head_chars(skill.body.trim(), per_skill_cap);
        let truncated_note = if body_len > per_skill_cap {
            if allow_write && !skill.path.is_empty() {
                format!("\n[Truncated for quota; read full SKILL.md at {} if needed.]", skill.path)
            } else {
                "\n[Truncated for quota.]".to_string()
            }
        } else {
            String::new()
        };
        sections.push(format!(
            "### Skill: {} ({})\n{}\n{}{}",
            skill.name, skill.id, skill.description, snippet, truncated_note
        ));
    }

    format!("\nAssigned Skills (follow strictly when relevant):\n{}", sections.join("\n\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_parse_save_discover_and_delete_skill_md() {
        let dir = TempDir::new().unwrap();
        let studai_root = dir.path().join("studai_skills");
        let project_root = dir.path().join("my_project");
        let fake_home = dir.path().join("home");

        // Save an editable Studai skill.
        let saved = save_studai_skill_in(
            &studai_root,
            "blender-mesh",
            "Blender Mesh Builder",
            "Create clean manifold 3D meshes via Blender Python.",
            "Always apply scale and verify saved .blend files.",
        )
        .unwrap();
        assert_eq!(saved.id, "blender-mesh");
        assert!(Path::new(&saved.path).is_file());

        // Add a project-level SKILL.md and a global Codex SKILL.md.
        let proj_skill_dir = project_root.join(".agents").join("skills").join("roblox-rojo");
        fs::create_dir_all(&proj_skill_dir).unwrap();
        fs::write(
            proj_skill_dir.join("SKILL.md"),
            "---\nname: Roblox Rojo\ndescription: Organize Luau scripts for Rojo.\n---\nPlace server modules under src/server/.\n",
        )
        .unwrap();

        let global_skill_dir = fake_home.join(".agents").join("skills").join("git-hygiene");
        fs::create_dir_all(&global_skill_dir).unwrap();
        fs::write(
            global_skill_dir.join("SKILL.md"),
            "---\nname: Git Hygiene\ndescription: Keep commits small.\n---\nRun tests before commit.\n",
        )
        .unwrap();

        let all = discover_skills_with_roots(&studai_root, Some(&project_root), &fake_home);
        assert_eq!(all.len(), 3);
        assert!(all.iter().any(|s| s.id == "blender-mesh" && s.editable && s.source == "studai"));
        assert!(all.iter().any(|s| s.id == "roblox-rojo" && !s.editable && s.source == "project"));
        assert!(all.iter().any(|s| s.id == "git-hygiene" && !s.editable && s.source == "Codex"));

        // Prompt injection includes ONLY assigned skills and respects progressive disclosure.
        let prompt_part = build_skill_prompt_section(&["roblox-rojo".into()], &all, false);
        assert!(prompt_part.contains("Roblox Rojo"));
        assert!(prompt_part.contains("src/server/"));
        assert!(!prompt_part.contains("Blender Mesh Builder"));

        // Path traversal rejected; valid delete works.
        assert!(delete_studai_skill_in(&studai_root, "../escape").is_err());
        delete_studai_skill_in(&studai_root, "blender-mesh").unwrap();
        assert!(!Path::new(&saved.path).exists());
    }

    #[test]
    fn test_progressive_disclosure_truncates_oversized_skills() {
        let huge = SkillInfo {
            id: "big-skill".into(),
            name: "Big Skill".into(),
            description: "Large reference workflow.".into(),
            body: "Step details. ".repeat(600),
            source: "studai".into(),
            path: "C:/skills/big-skill/SKILL.md".into(),
            editable: true,
        };
        let rendered = build_skill_prompt_section(&["big-skill".into()], &[huge], true);
        assert!(rendered.contains("[Truncated for quota; read full SKILL.md at C:/skills/big-skill/SKILL.md if needed.]"));
        assert!(rendered.chars().count() < 2200);
    }
}
