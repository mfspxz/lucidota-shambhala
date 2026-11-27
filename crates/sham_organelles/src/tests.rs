use super::*;

#[test]
fn organelle_set_has_four() {
    assert_eq!(organelle_set().len(), 4);
}
#[test]
fn all_manifests_valid() {
    for o in organelle_set() {
        assert!(o.check_manifest().is_ok(), "{}", o.manifest.name);
        assert!(o.manifest.transports.contains(&Transport::Native));
    }
}
#[test]
fn native_rest_equivalence() {
    // behavioral equivalence: same input -> same output across transports
    let cases: Vec<(&str, Vec<(&str, &str)>)> = vec![
        ("sham.route", vec![("from_lat", "49.2"), ("from_lon", "-122.9"), ("to_lat", "49.21"), ("to_lon", "-122.91")]),
        ("sham.suggest-zone", vec![("class", "Car"), ("zones", "1:10:2,2:10:9")]),
        ("sham.validate-ping", vec![("lat", "49.2"), ("lon", "-122.9"), ("ts_ms", "1000")]),
        ("sham.eta", vec![("dist_m", "6000"), ("speed_kmh", "30")]),
    ];
    for o in organelle_set() {
        let (_, pairs) = cases.iter().find(|(n, _)| *n == o.manifest.name).unwrap();
        let a = args(pairs);
        assert_eq!(o.invoke_native(&a), o.invoke_rest(&a), "{}", o.manifest.name);
    }
}
#[test]
fn suggest_zone_organelle_picks_roomiest() {
    let o = organelle_set().into_iter().find(|o| o.manifest.name == "sham.suggest-zone").unwrap();
    let out = o.invoke_native(&args(&[("class", "Car"), ("zones", "1:10:9,2:10:0")])).unwrap();
    assert!(out.contains("\"zone_id\":2"), "{}", out);
    let none = o.invoke_native(&args(&[("class", "Car"), ("zones", "1:10:10")])).unwrap();
    assert!(none.contains("null"), "{}", none);
}

// ---- C2X-136: the runtime loads all 11 manifests ----

#[test]
fn full_set_has_eleven_unique_codons() {
    let set = full_organelle_set();
    assert_eq!(set.len(), 11);
    let mut codons: Vec<String> = set.iter().map(|o| o.manifest().codon.clone()).collect();
    codons.sort();
    codons.dedup();
    assert_eq!(codons.len(), 11, "codons must be unique: {codons:?}");
    for want in ["sr", "sz", "vn", "et", "sa", "sb", "st", "sg", "ly", "od", "vh"] {
        assert!(codons.iter().any(|c| c == want), "missing codon {want}");
    }
}

#[test]
fn full_host_registers_all_eleven() {
    let host = load_full_host().expect("all 11 organelles must register");
    let n = host.verify_chain().expect("receipt chain must verify");
    assert!(n >= 11, "11 registrations = >=11 receipts, got {n}");
}

#[test]
fn all_eleven_static_manifests_validate() {
    // the load verdict per manifest in organelles/, per C2X-136 acceptance
    let files = [
        "sham-astar.manifest.json",
        "sham-eta.manifest.json",
        "sham-gesture.manifest.json",
        "sham-layers.manifest.json",
        "sham-odin-svc.manifest.json",
        "sham-offline.manifest.json",
        "sham-ping.manifest.json",
        "sham-redteam.manifest.json",
        "sham-route.manifest.json",
        "sham-vehicles.manifest.json",
        "sham-zone.manifest.json",
    ];
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../organelles");
    for f in files {
        let text = std::fs::read_to_string(format!("{dir}/{f}")).expect(f);
        let v: serde_json::Value = serde_json::from_str(&text).expect(f);
        organelle_manifest::validate_manifest_json(&v)
            .unwrap_or_else(|e| panic!("{f} must validate: {e:?}"));
    }
}

#[test]
fn full_host_serves_the_previously_missing_seven() {
    // each of the 7 adapters that organelle_set() could not load,
    // called once through the full host with a minimal valid input
    let host = load_full_host().unwrap();
    // write-class ops fail closed without their sham.* capabilities
    // (MAPPING.md); the harness grants exactly the five the set declares
    let caps: Vec<String> = [
        "sham.offline.write",
        "sham.gesture.write",
        "sham.layers.write",
        "sham.odin.execute",
        "sham.vehicles.write",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let ctx = organelle_host::CallContext::new("c2x-136-harness", caps);
    let graph = serde_json::json!({
        "nodes": [{"id": 1, "lat": 49.28, "lon": -123.12},
                  {"id": 2, "lat": 49.281, "lon": -123.121},
                  {"id": 3, "lat": 49.282, "lon": -123.122}],
        "streets": [{"id": 10, "name": "a", "from": 1, "to": 2, "width_cm": 500},
                    {"id": 11, "name": "b", "from": 2, "to": 3, "width_cm": 500},
                    {"id": 12, "name": "c", "from": 1, "to": 3, "width_cm": 500}],
        "from": 1, "to": 3, "class": "car"});
    let out = host.call(&ctx, "sa", "route", graph).expect("sham-astar serves");
    assert!(out.output.get("dist_m").is_some());
    let out = host.call(&ctx, "sb", "len", serde_json::json!({})).expect("sham-offline serves");
    assert_eq!(out.output.get("len").and_then(|v| v.as_u64()), Some(0));
    let out = host.call(&ctx, "st", "passes", serde_json::json!({})).expect("sham-redteam serves");
    assert!(out.output.get("passes").is_some());
    host.call(&ctx, "sg", "touch", serde_json::json!({"lat": 49.28, "lon": -123.12, "t_ms": 100}))
        .expect("sham-gesture serves");
    let out = host.call(&ctx, "ly", "render_order", serde_json::json!({})).expect("sham-layers serves");
    assert!(out.output.is_object());
    host.call(&ctx, "od", "features_in", serde_json::json!({"batch": "dispatch"}))
        .expect("sham-odin-svc serves");
    let out = host.call(&ctx, "vh", "count", serde_json::json!({})).expect("sham-vehicles serves");
    assert_eq!(out.output.get("count").and_then(|v| v.as_u64()), Some(0));
    host.verify_chain().expect("receipt chain must verify after calls");
}
