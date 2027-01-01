use super::*;
use std::collections::BTreeMap;

pub fn generate(data: &Path) -> BuildResult<String> {
    let mut declarations = Vec::new();
    for path in json_files(&data.join("components"))? {
        let value: Value = serde_json::from_str(&fs::read_to_string(&path)?)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        declarations.push(value);
    }
    let vocabulary = collect_vocabulary(&declarations);
    let mut out = String::new();
    vocabulary_code(&mut out, &vocabulary);

    let mut reports = Vec::new();
    let mut type_owner: BTreeMap<String, String> = BTreeMap::new();
    for declaration in &declarations {
        let name = str_field(declaration, "name").ok_or("component declaration has no name")?;
        let component = Component {
            name,
            type_name: pascal(name),
            declaration,
        };
        let mut report = Report {
            name: name.to_owned(),
            options: 0,
            generated: 0,
            unsupported: Vec::new(),
            constraints: 0,
            enforced: 0,
            states: 0,
            slots: 0,
            anatomy: 0,
        };
        let mut body = String::new();
        options_code(&mut body, &component, &mut report)?;
        states_code(&mut body, &component, &mut report)?;
        let parts = anatomy_code(&mut body, &component, &mut report)?;
        slots_code(&mut body, &component, &parts, &mut report)?;
        accessibility_code(&mut body, &component, &vocabulary);
        for line in body.lines() {
            let declared = line
                .strip_prefix("pub enum ")
                .or_else(|| line.strip_prefix("pub struct "))
                .map(|rest| rest.trim_end_matches([' ', '{', ';']).to_owned());
            if let Some(declared) = declared
                && let Some(previous) = type_owner.insert(declared.clone(), name.to_owned())
            {
                return Err(
                    format!("type name {declared} collides between {previous} and {name}").into(),
                );
            }
        }
        out.push_str(&body);
        reports.push(report);
    }
    reports_code(&mut out, &reports);
    Ok(out)
}
