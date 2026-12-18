//! ARA 1891 Sports Away Trip Planner — core (no external crates).

#[derive(Clone, Debug)]
pub struct Match {
    pub opponent: String,
    pub city: String,
    pub date: String,
    pub kickoff: String, // "19:45"
    pub distance_km: f64,
    pub ticket: f64,
    pub transport: f64,
    pub away_capacity: f64,
    pub demand_pct: f64,
}

#[derive(Clone, Debug)]
pub struct Item {
    pub name: String,
    pub sub: String,
    pub cost: f64,
    pub metric: f64,
    pub badge: String,
    pub depart: String,
    pub fan_zone: String,
    pub home: String,
    pub overnight: bool,
    pub group_total: f64,
    pub risk: String,
}

pub struct Summary {
    pub items: Vec<Item>,
    pub group: i64,
    pub overnight_count: usize,
    pub riskiest: String,
    pub cheapest_total: f64,
}

pub fn demo_matches() -> Vec<Match> {
    vec![
        Match { opponent: "North City".into(), city: "North City".into(), date: "2027-02-06".into(),
            kickoff: "19:45".into(), distance_km: 320.0, ticket: 45.0, transport: 68.0,
            away_capacity: 3000.0, demand_pct: 92.0 },
        Match { opponent: "Harbor United".into(), city: "Harbor Town".into(), date: "2027-02-20".into(),
            kickoff: "16:00".into(), distance_km: 140.0, ticket: 38.0, transport: 34.0,
            away_capacity: 1800.0, demand_pct: 64.0 },
        Match { opponent: "Mountain Rovers".into(), city: "Alto Pico".into(), date: "2027-03-06".into(),
            kickoff: "21:00".into(), distance_km: 520.0, ticket: 52.0, transport: 110.0,
            away_capacity: 2500.0, demand_pct: 81.0 },
        Match { opponent: "Capital FC".into(), city: "Capital".into(), date: "2027-03-20".into(),
            kickoff: "18:30".into(), distance_km: 260.0, ticket: 60.0, transport: 55.0,
            away_capacity: 5000.0, demand_pct: 97.0 },
    ]
}

fn to_min(t: &str) -> Result<i64, String> {
    let mut it = t.split(':');
    let h: i64 = it.next().and_then(|v| v.parse().ok()).ok_or("bad time")?;
    let m: i64 = it.next().and_then(|v| v.parse().ok()).ok_or("bad time")?;
    Ok(h * 60 + m)
}

fn hhmm(v: i64) -> String {
    let v = ((v % 1440) + 1440) % 1440;
    format!("{:02}:{:02}", v / 60, v % 60)
}

/// Road time at 80 km/h plus a 45-minute buffer (parking, turnstiles).
pub fn travel_min(distance_km: f64) -> i64 {
    (distance_km / 80.0 * 60.0).ceil() as i64 + 45
}

pub fn plan(matches: &[Match], group: i64) -> Result<Summary, String> {
    if matches.is_empty() {
        return Err("no matches".into());
    }
    if group < 1 {
        return Err("group must be >= 1".into());
    }
    let mut items = Vec::new();
    let mut riskiest = String::new();
    let mut max_demand = -1.0;
    let mut cheapest = f64::INFINITY;
    for m in matches {
        if m.distance_km < 0.0 || m.ticket < 0.0 || m.transport < 0.0 {
            return Err(format!("invalid match: {}", m.opponent));
        }
        let kick = to_min(&m.kickoff)?;
        let travel = travel_min(m.distance_km);
        let fan_zone = kick - 120; // meet two hours before kickoff
        let depart = fan_zone - travel;
        let home = kick + 120 + travel; // match + exit + road home
        let overnight = home > 26 * 60 || depart < 5 * 60;
        let risk = if m.demand_pct >= 95.0 {
            "sell-out likely"
        } else if m.demand_pct >= 85.0 {
            "selling fast"
        } else if m.demand_pct >= 60.0 {
            "steady"
        } else {
            "plenty left"
        };
        if m.demand_pct > max_demand {
            max_demand = m.demand_pct;
            riskiest = m.opponent.clone();
        }
        let per = m.ticket + m.transport;
        let total = per * group as f64;
        if total < cheapest {
            cheapest = total;
        }
        items.push(Item {
            name: format!("{} (away)", m.opponent),
            sub: format!("{} · {} · kickoff {}", m.city, m.date, m.kickoff),
            cost: per,
            metric: m.distance_km,
            badge: if overnight { "overnight advised".into() } else { risk.into() },
            depart: hhmm(depart),
            fan_zone: hhmm(fan_zone),
            home: hhmm(home),
            overnight,
            group_total: total,
            risk: risk.into(),
        });
    }
    let overnight_count = items.iter().filter(|x| x.overnight).count();
    Ok(Summary { items, group, overnight_count, riskiest, cheapest_total: cheapest })
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

pub fn summary_json(s: &Summary) -> String {
    let items: Vec<String> = s.items.iter().map(|x| format!(
        "{{\"name\":\"{}\",\"sub\":\"{}\",\"cost\":{:.2},\"metric\":{:.0},\"badge\":\"{}\",\"depart\":\"{}\",\"fan_zone\":\"{}\",\"home\":\"{}\",\"overnight\":{},\"group_total\":{:.2},\"risk\":\"{}\"}}",
        esc(&x.name), esc(&x.sub), x.cost, x.metric, esc(&x.badge), x.depart, x.fan_zone,
        x.home, x.overnight, x.group_total, x.risk)).collect();
    format!("{{\"items\":[{}],\"group\":{},\"overnight_count\":{},\"riskiest\":\"{}\",\"cheapest_total\":{:.2}}}",
        items.join(","), s.group, s.overnight_count, esc(&s.riskiest), s.cheapest_total)
}

pub fn show(s: &Summary, lang: &str) -> String {
    let title = match lang {
        "pt" => "ARA 1891 — Planejador de Viagem de Torcida Visitante (demo, 2026-12-18)",
        "es" => "ARA 1891 — Planificador de Viaje de Afición Visitante (demo, 2026-12-18)",
        _ => "ARA 1891 — Sports Away Trip Planner (demo, 2026-12-18)",
    };
    let mut out = String::from(title) + "\n";
    for x in &s.items {
        out += &format!("- {:<24} depart {} · fan zone {} · home {} · per fan {:.2} · group {:.2} · {}{}\n",
            x.name, x.depart, x.fan_zone, x.home, x.cost, x.group_total, x.risk,
            if x.overnight { " · OVERNIGHT" } else { "" });
    }
    out += &format!("{} away matches · group {} · {} overnight · riskiest tickets {} · cheapest group total {:.2}\n",
        s.items.len(), s.group, s.overnight_count, s.riskiest, s.cheapest_total);
    out
}
