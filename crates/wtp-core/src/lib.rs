//! Pure-Rust municipal water-treatment process stages, checklist, and listing
//! metadata for Durgapur Water Treatment Plant.
//! Facility details are from Google Maps; stage cards are standard process overviews.

pub const NAME: &str = "Durgapur Water Treatment Plant";
pub const CATEGORY: &str = "Water treatment plant";
pub const ADDRESS: &str = "H87P+WG, B-Zone, Durgapur, West Bengal 713205";
pub const MAPS_URL: &str = "https://maps.app.goo.gl/8YNPnAJ9YMhSucoAA";
pub const HERO_IMAGE: &str = "assets/plant-satellite.jpg";

pub const CATEGORIES: &[&str] = &[
    "All",
    "Intake & Screening",
    "Coagulation & Filtration",
    "Disinfection & Quality",
    "Distribution & Safety",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageItem {
    pub id: u32,
    pub name: &'static str,
    pub category: &'static str,
    pub note: &'static str,
}

pub const STAGES: &[StageItem] = &[
    StageItem {
        id: 1,
        name: "Raw Water Intake & Bar Screening",
        category: "Intake & Screening",
        note: "Coarse bar screens remove floating debris before raw water enters treatment.",
    },
    StageItem {
        id: 2,
        name: "Aeration & Pre-Settling",
        category: "Intake & Screening",
        note: "Aeration strips dissolved gases and stabilizes incoming raw water quality.",
    },
    StageItem {
        id: 3,
        name: "Coagulation & Flocculation",
        category: "Coagulation & Filtration",
        note: "Rapid mixing and gentle flocculation bind fine suspended solids into flocs.",
    },
    StageItem {
        id: 4,
        name: "Sedimentation & Rapid Sand Filtration",
        category: "Coagulation & Filtration",
        note: "Clarifier basins settle heavy flocs before multi-media sand bed filtration.",
    },
    StageItem {
        id: 5,
        name: "Chlorination & Disinfection",
        category: "Disinfection & Quality",
        note: "Controlled disinfection neutralizes pathogens and maintains safe residual levels.",
    },
    StageItem {
        id: 6,
        name: "Turbidity, pH & Residual Monitoring",
        category: "Disinfection & Quality",
        note: "Continuous water-quality checks verify clarity, pH balance, and safety.",
    },
    StageItem {
        id: 7,
        name: "Clear-Water Reservoir & Pumping",
        category: "Distribution & Safety",
        note: "Treated water is stored in clear-water sumps for pressurized supply.",
    },
    StageItem {
        id: 8,
        name: "B-Zone Supply & Facility Safety",
        category: "Distribution & Safety",
        note: "Serves the B-Zone Durgapur corridor near Rajhir Nala and Mohunbagan Ave.",
    },
];

/// Filters water-treatment stages by category ("All" or empty returns all) and query.
pub fn filter_stages(category: &str, query: &str) -> Vec<&'static StageItem> {
    let q = query.trim().to_ascii_lowercase();
    STAGES
        .iter()
        .filter(|s| {
            let cat_ok = category.is_empty()
                || category.eq_ignore_ascii_case("all")
                || s.category.eq_ignore_ascii_case(category);
            if !cat_ok {
                return false;
            }
            if q.is_empty() {
                return true;
            }
            s.name.to_ascii_lowercase().contains(&q)
                || s.category.to_ascii_lowercase().contains(&q)
                || s.note.to_ascii_lowercase().contains(&q)
        })
        .collect()
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Returns a JSON array of matching treatment stages.
pub fn stages_json(category: &str, query: &str) -> String {
    let rows: Vec<String> = filter_stages(category, query)
        .iter()
        .map(|s| {
            format!(
                "{{\"id\":{},\"name\":\"{}\",\"category\":\"{}\",\"note\":\"{}\"}}",
                s.id,
                esc(s.name),
                esc(s.category),
                esc(s.note)
            )
        })
        .collect();
    format!("[{}]", rows.join(","))
}

/// Counts unique valid stage IDs in a comma-separated checklist.
pub fn checklist_count(ids_csv: &str) -> usize {
    let mut seen: Vec<u32> = Vec::new();
    for part in ids_csv.split(',') {
        if let Ok(id) = part.trim().parse::<u32>() {
            if STAGES.iter().any(|s| s.id == id) && !seen.contains(&id) {
                seen.push(id);
            }
        }
    }
    seen.len()
}

/// Returns `{"count":N}` for the given comma-separated checklist IDs.
pub fn checklist_summary_json(ids_csv: &str) -> String {
    format!("{{\"count\":{}}}", checklist_count(ids_csv))
}

/// Returns the category filter list as a JSON array.
pub fn categories_json() -> String {
    let rows: Vec<String> = CATEGORIES
        .iter()
        .map(|c| format!("\"{}\"", esc(c)))
        .collect();
    format!("[{}]", rows.join(","))
}

/// Maps viewport width in CSS pixels to a responsive screen tier.
pub fn viewport_tier(width: u32) -> &'static str {
    match width {
        0..=379 => "xs",
        380..=767 => "mobile",
        768..=1023 => "tablet",
        1024..=1599 => "desktop",
        _ => "ultrawide",
    }
}

/// Returns verified Google Maps listing metadata as JSON.
pub fn listing_meta_json() -> String {
    format!(
        "{{\"name\":\"{}\",\"category\":\"{}\",\"address\":\"{}\",\"maps_url\":\"{}\",\"hero_image\":\"{}\"}}",
        esc(NAME),
        esc(CATEGORY),
        esc(ADDRESS),
        esc(MAPS_URL),
        esc(HERO_IMAGE)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_returns_full_list() {
        assert_eq!(filter_stages("All", "").len(), STAGES.len());
        assert_eq!(filter_stages("", "").len(), STAGES.len());
    }

    #[test]
    fn category_and_search_filter_case_insensitive() {
        assert_eq!(filter_stages("intake & screening", "").len(), 2);
        assert_eq!(filter_stages("COAGULATION & FILTRATION", "").len(), 2);
        assert_eq!(filter_stages("Disinfection & Quality", "").len(), 2);
        assert_eq!(filter_stages("Distribution & Safety", "").len(), 2);
        assert_eq!(filter_stages("All", "sand").len(), 1);
        assert!(filter_stages("Intake & Screening", "sand").is_empty());
    }

    #[test]
    fn ids_are_unique() {
        for s in STAGES {
            assert_eq!(STAGES.iter().filter(|x| x.id == s.id).count(), 1);
        }
    }

    #[test]
    fn checklist_counts_valid_unique_ids() {
        assert_eq!(checklist_count("1,4,4,8"), 3);
        assert_eq!(checklist_count("99,bad,,2"), 1);
        assert_eq!(checklist_count(""), 0);
        assert_eq!(checklist_summary_json("3,5"), "{\"count\":2}");
    }

    #[test]
    fn categories_and_viewport_tiers_work() {
        let cats = categories_json();
        assert!(cats.starts_with('[') && cats.contains("Disinfection & Quality"));
        assert_eq!(viewport_tier(320), "xs");
        assert_eq!(viewport_tier(390), "mobile");
        assert_eq!(viewport_tier(768), "tablet");
        assert_eq!(viewport_tier(1440), "desktop");
        assert_eq!(viewport_tier(2560), "ultrawide");
    }

    #[test]
    fn listing_details_from_maps() {
        let meta = listing_meta_json();
        assert!(meta.contains("Durgapur Water Treatment Plant"));
        assert!(meta.contains("assets/plant-satellite.jpg"));
        assert!(ADDRESS.contains("H87P+WG") && ADDRESS.contains("713205"));
        assert!(MAPS_URL.starts_with("https://maps.app.goo.gl/"));
    }
}
