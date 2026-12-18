//! ARA 1815 Jet Lag Planner core: direction/zones -> adjustment schedule.
//! Rule of thumb only (about one day per zone eastbound, faster westbound);
//! not medical advice. Standard library only, zero crates.

#[derive(Debug, Clone, PartialEq)]
pub struct PlanInput {
    pub from_offset: f64,
    pub to_offset: f64,
    pub usual_wake: f64,
    pub usual_sleep: f64,
    pub pre_days: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DayPlan {
    pub day: i64,
    pub wake: f64,
    pub sleep: f64,
    pub shift_hours: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlanResult {
    pub direction: String,
    pub zones: f64,
    pub adjust_days: i64,
    pub shift_per_day_min: i64,
    pub light: String,
    pub schedule: Vec<DayPlan>,
    pub verdict: String,
    pub recommendations: Vec<String>,
}

fn wrap24(h: f64) -> f64 {
    let mut v = h % 24.0;
    if v < 0.0 {
        v += 24.0;
    }
    (v * 100.0).round() / 100.0
}

pub fn plan(input: &PlanInput) -> Result<PlanResult, String> {
    if !(-12.0..=14.0).contains(&input.from_offset) || !(-12.0..=14.0).contains(&input.to_offset) {
        return Err("offsets must be between -12 and 14".into());
    }
    if !(0.0..24.0).contains(&input.usual_wake) || !(0.0..24.0).contains(&input.usual_sleep) {
        return Err("usualWake/usualSleep must be between 0 and 23".into());
    }
    if !(0..=14).contains(&input.pre_days) {
        return Err("preDays must be between 0 and 14".into());
    }
    let mut diff = input.to_offset - input.from_offset;
    while diff > 12.0 {
        diff -= 24.0;
    }
    while diff <= -12.0 {
        diff += 24.0;
    }
    let zones = diff.abs();
    let (direction, sign, light) = if diff > 0.0 {
        ("east", 1.0, "morning")
    } else if diff < 0.0 {
        ("west", -1.0, "evening")
    } else {
        ("none", 0.0, "none")
    };
    let adjust_days = if zones == 0.0 {
        0
    } else if direction == "east" {
        zones.ceil() as i64
    } else {
        (zones * 0.66).ceil() as i64
    };
    let shift_per_day_min = if input.pre_days > 0 && zones > 0.0 {
        ((zones * 60.0 / input.pre_days as f64).min(60.0)).round() as i64
    } else {
        0
    };
    let pre_shift_total = (shift_per_day_min as f64 * input.pre_days as f64 / 60.0).min(zones);
    let rate = if direction == "west" { 1.5 } else { 1.0 };
    let mut schedule = Vec::new();
    for day in -input.pre_days..=adjust_days {
        let (shift, wake, sleep) = if day < 0 {
            // At home: move wake/sleep toward destination time.
            let s = ((input.pre_days + day + 1) as f64 * shift_per_day_min as f64 / 60.0).min(zones);
            (s, wrap24(input.usual_wake - sign * s), wrap24(input.usual_sleep - sign * s))
        } else {
            // At destination: body clock converges to the usual local hours.
            let s = (pre_shift_total + (day as f64 + 1.0) * rate).min(zones);
            let remaining = zones - s;
            (s, wrap24(input.usual_wake + sign * remaining), wrap24(input.usual_sleep + sign * remaining))
        };
        schedule.push(DayPlan { day, wake, sleep, shift_hours: (shift * 100.0).round() / 100.0 });
    }
    let verdict = if zones <= 2.0 {
        "mild"
    } else if zones <= 6.0 {
        "moderate"
    } else {
        "strong"
    };
    let mut recommendations = Vec::new();
    if zones > 0.0 {
        recommendations.push("pre".to_string());
    }
    recommendations.push("anchor".to_string());
    if zones > 2.0 {
        recommendations.push("nap".to_string());
    }
    Ok(PlanResult {
        direction: direction.to_string(),
        zones,
        adjust_days,
        shift_per_day_min,
        light: light.to_string(),
        schedule,
        verdict: verdict.to_string(),
        recommendations,
    })
}

pub fn demo_input() -> PlanInput {
    PlanInput { from_offset: -3.0, to_offset: 9.0, usual_wake: 7.0, usual_sleep: 23.0, pre_days: 3 }
}

pub fn demo_result() -> PlanResult {
    plan(&demo_input()).expect("demo input is valid")
}

/// Minimal flat-object JSON number extractor (input shape is fixed and flat).
pub fn json_number(src: &str, key: &str) -> Option<f64> {
    let needle = format!("\"{}\"", key);
    let at = src.find(&needle)? + needle.len();
    let rest = src[at..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (i, c) in rest.char_indices() {
        if c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E') {
            end = i + c.len_utf8();
        } else {
            break;
        }
    }
    if end == 0 {
        return None;
    }
    rest[..end].parse::<f64>().ok()
}

pub fn parse_input(src: &str) -> Result<PlanInput, String> {
    Ok(PlanInput {
        from_offset: json_number(src, "fromOffset").ok_or("fromOffset required")?,
        to_offset: json_number(src, "toOffset").ok_or("toOffset required")?,
        usual_wake: json_number(src, "usualWake").ok_or("usualWake required")?,
        usual_sleep: json_number(src, "usualSleep").ok_or("usualSleep required")?,
        pre_days: json_number(src, "preDays").ok_or("preDays required")? as i64,
    })
}

fn num(v: f64) -> String {
    if v == v.trunc() {
        format!("{}", v as i64)
    } else {
        format!("{:.2}", v)
    }
}

pub fn result_json(r: &PlanResult) -> String {
    let days: Vec<String> = r
        .schedule
        .iter()
        .map(|d| format!("{{\"day\":{},\"wake\":{},\"sleep\":{},\"shiftHours\":{}}}", d.day, num(d.wake), num(d.sleep), num(d.shift_hours)))
        .collect();
    let recs: Vec<String> = r.recommendations.iter().map(|c| format!("\"{}\"", c)).collect();
    format!(
        "{{\"direction\":\"{}\",\"zones\":{},\"adjustDays\":{},\"shiftPerDayMin\":{},\"light\":\"{}\",\"schedule\":[{}],\"verdict\":\"{}\",\"recommendations\":[{}]}}",
        r.direction, num(r.zones), r.adjust_days, r.shift_per_day_min, r.light,
        days.join(","), r.verdict, recs.join(",")
    )
}

pub fn grafico_svg() -> String {
    let r = demo_result();
    let mut body = String::new();
    let total = r.schedule.len().max(2) as f64;
    for (i, d) in r.schedule.iter().enumerate() {
        let f = i as f64 / (total - 1.0);
        let ang = std::f64::consts::PI * (1.0 - f);
        let x = 440.0 + 360.0 * ang.cos();
        let y = 300.0 - 205.0 * ang.sin();
        body.push_str(&format!(
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"10\" fill=\"#818cf8\" stroke=\"#0a101c\" stroke-width=\"3\"/><text x=\"{:.1}\" y=\"{:.1}\" fill=\"#9fb0c3\" font-size=\"12\" text-anchor=\"middle\" font-family=\"sans-serif\">{}</text>",
            x, y, x, y + 30.0, d.day
        ));
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 380\"><rect width=\"880\" height=\"380\" rx=\"18\" fill=\"#0a101c\"/>\
<text x=\"36\" y=\"46\" fill=\"#e8eef7\" font-size=\"24\" font-weight=\"bold\" font-family=\"sans-serif\">ARA 1815 · Jet Lag Planner</text>\
<text x=\"36\" y=\"74\" fill=\"#818cf8\" font-size=\"15\" font-family=\"sans-serif\">{} zones {} · adjust {} days · shift {} min/day before departure</text>\
<path d=\"M80 300 A 360 205 0 0 1 800 300\" fill=\"none\" stroke=\"#818cf8\" stroke-width=\"9\" stroke-linecap=\"round\"/>{}</svg>\n",
        num(r.zones), r.direction, r.adjust_days, r.shift_per_day_min, body
    )
}
