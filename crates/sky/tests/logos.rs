use casyopea_sky::Logo;

fn logo_of(server: &str) -> Option<&'static str> {
    Logo::of_server(server).map(Logo::name)
}

#[test]
fn servers_are_recognized_however_they_are_named() {
    assert_eq!(logo_of("github"), Some("github"));
    assert_eq!(logo_of("claude.ai Google Drive"), Some("googledrive"));
    assert_eq!(logo_of("claude_ai_Figma"), Some("figma"));
    assert_eq!(logo_of("plugin:stripe:stripe"), Some("stripe"));
    assert_eq!(logo_of("postgres-mcp"), Some("postgresql"));
}

#[test]
fn unknown_servers_have_no_logo() {
    assert_eq!(logo_of("internal-api"), None);
    assert_eq!(logo_of("claude.ai Claude Docs"), None);
    assert_eq!(logo_of(""), None);
}

#[test]
fn names_are_not_shared_between_logos() {
    for logo in Logo::all() {
        assert_eq!(Logo::named(logo.name()), Some(logo));
    }
}

#[test]
fn every_entry_in_the_file_is_drawable() {
    let entries = include_str!("../assets/logos.txt").matches("@ ").count();
    assert_eq!(Logo::all().len(), entries);
}

#[test]
fn every_initial_can_be_drawn() {
    let letters = include_str!("../assets/letters.txt");
    let names: Vec<_> = letters
        .split("\n\n")
        .filter_map(|art| art.lines().next())
        .collect();
    for initial in ('A'..='Z').chain('0'..='9').chain(['?']) {
        assert!(names.contains(&initial.to_string().as_str()), "{initial}");
    }
}
