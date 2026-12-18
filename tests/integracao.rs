use ara1815::{demo_result, grafico_svg, parse_input, plan, result_json, PlanInput};

#[test]
fn demo_east_twelve_zones() {
    let r = demo_result();
    assert_eq!(r.direction, "east");
    assert_eq!(r.zones, 12.0);
    assert_eq!(r.adjust_days, 12);
    assert_eq!(r.shift_per_day_min, 60);
    assert_eq!(r.light, "morning");
    assert_eq!(r.verdict, "strong");
    assert_eq!(r.schedule.first().unwrap().day, -3);
    assert_eq!(r.schedule.last().unwrap().wake, 7.0);
}

#[test]
fn westbound_is_faster_and_evening_light() {
    let r = plan(&PlanInput { from_offset: 1.0, to_offset: -5.0, usual_wake: 7.0, usual_sleep: 23.0, pre_days: 2 }).unwrap();
    assert_eq!(r.direction, "west");
    assert_eq!(r.zones, 6.0);
    assert_eq!(r.adjust_days, 4);
    assert_eq!(r.light, "evening");
    assert_eq!(r.verdict, "moderate");
}

#[test]
fn no_zone_change_and_validation() {
    let r = plan(&PlanInput { from_offset: -3.0, to_offset: -3.0, usual_wake: 7.0, usual_sleep: 23.0, pre_days: 0 }).unwrap();
    assert_eq!(r.direction, "none");
    assert_eq!(r.adjust_days, 0);
    assert!(plan(&PlanInput { from_offset: 99.0, to_offset: 0.0, usual_wake: 7.0, usual_sleep: 23.0, pre_days: 0 }).is_err());
    assert!(parse_input("{}").is_err());
}

#[test]
fn json_roundtrip_and_chart_deterministic() {
    let input = parse_input("{\"fromOffset\":-3,\"toOffset\":9,\"usualWake\":7,\"usualSleep\":23,\"preDays\":3}").unwrap();
    let json = result_json(&plan(&input).unwrap());
    assert!(json.contains("\"zones\":12"));
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("Jet Lag"));
}

#[test]
fn trilingual_page_and_readmes() {
    let pagina = include_str!("../src/pagina.html");
    for needle in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                   "localStorage.getItem('ara1815-lang')||'en'", "Arco circadiano", "arco circadiano"] {
        assert!(pagina.contains(needle), "page missing {}", needle);
    }
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap_or_else(|_| panic!("missing {}", f));
        assert!(txt.contains("README.pt-BR.md") && txt.contains("assets/demo.gif"), "{}", f);
    }
}
