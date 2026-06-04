use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabRow {
    pub position: usize,
    pub name: String,
    pub active: bool,
    pub id: Option<usize>,
}

#[derive(Debug, Deserialize)]
struct ZellijTabJsonRow {
    position: usize,
    name: Option<String>,
    active: Option<bool>,
    #[serde(alias = "tab_id")]
    id: Option<usize>,
}

pub fn parse_zellij_tabs(json: &str) -> Result<Vec<TabRow>, String> {
    let rows: Vec<ZellijTabJsonRow> =
        serde_json::from_str(json).map_err(|err| format!("invalid zellij tabs JSON: {err}"))?;
    Ok(rows
        .into_iter()
        .map(|row| TabRow {
            position: row.position,
            name: row
                .name
                .filter(|name| !name.trim().is_empty())
                .unwrap_or_else(|| format!("Tab {}", row.position + 1)),
            active: row.active.unwrap_or(false),
            id: row.id,
        })
        .collect())
}

pub fn render_tab_manager(rows: &[TabRow], selected: Option<usize>) -> String {
    let mut output = String::new();
    output.push_str("NoMux Tabs                                      [Q] Close\n");
    if rows.is_empty() {
        output.push_str("No tabs reported by Zellij.\n");
    } else {
        for (index, row) in rows.iter().enumerate() {
            let marker = if selected == Some(index) { ">" } else { " " };
            let current = if row.active { "        current" } else { "" };
            output.push_str(&format!(
                "{marker} [{}] {}{}\n",
                row.position + 1,
                sanitize_tab_name(&row.name),
                current
            ));
        }
    }
    let close_hint = if selected
        .and_then(|index| rows.get(index))
        .and_then(|row| row.id)
        .is_some()
    {
        "[K] Close selected..."
    } else {
        "[K] Close current help"
    };
    output.push_str(&format!(
        "\n[number] Select   [Enter/S] Switch   [N] New tab   {close_hint}   [R] Refresh   [Q] Close\n"
    ));
    output
}

fn sanitize_tab_name(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}
