use super::*;

fn api() -> Api {
    let mut a = Api::new();
    a.auth.issue("tok-lead", "lead");
    a
}
fn authed(method: Method, path: &str) -> Request {
    Request::new(method, path).bearer("tok-lead")
}

#[test]
fn health_no_auth() {
    let mut a = api();
    let r = a.handle(&Request::new(Method::Get, "/health"));
    assert_eq!(r.status, 200);
}
#[test]
fn zones_requires_auth() {
    let mut a = api();
    let r = a.handle(&Request::new(Method::Get, "/zones"));
    assert_eq!(r.status, 401);
}
#[test]
fn bad_token_rejected() {
    let mut a = api();
    let r = a.handle(&Request::new(Method::Get, "/zones").bearer("nope"));
    assert_eq!(r.status, 401);
}
#[test]
fn create_zone_roundtrip() {
    let mut a = api();
    let r = a.handle(&authed(Method::Post, "/zones").body("name=north&capacity=50"));
    assert_eq!(r.status, 201);
    let r2 = a.handle(&authed(Method::Get, "/zones"));
    assert!(r2.body.contains("north"));
    assert!(r2.body.contains("\"capacity\":50"));
}
#[test]
fn create_zone_bad_capacity() {
    let mut a = api();
    let r = a.handle(&authed(Method::Post, "/zones").body("name=x&capacity=0"));
    assert_eq!(r.status, 400);
}
#[test]
fn car_park_release_flow() {
    let mut a = api();
    a.handle(&authed(Method::Post, "/zones").body("name=z&capacity=5"));
    let zid = 1001u64; // first nid
    a.handle(&authed(Method::Post, "/cars").body("plate=BC123"));
    let cid = 1002u64;
    let rp = a.handle(&authed(Method::Post, "/park").body(&format!("car={}&zone={}", cid, zid)));
    assert_eq!(rp.status, 200);
    assert!(rp.body.contains("park"));
    let ro = a.handle(&authed(Method::Get, "/occupancy"));
    assert!(ro.body.contains("20.00"));
    let rr = a.handle(&authed(Method::Post, "/release").body(&format!("car={}", cid)));
    assert_eq!(rr.status, 200);
}
#[test]
fn park_unknown_car_400() {
    let mut a = api();
    let r = a.handle(&authed(Method::Post, "/park").body("car=1&zone=2"));
    assert_eq!(r.status, 400);
}
#[test]
fn receipts_endpoint() {
    let mut a = api();
    a.handle(&authed(Method::Post, "/zones").body("name=z&capacity=5"));
    a.handle(&authed(Method::Post, "/cars").body("plate=P1"));
    a.handle(&authed(Method::Post, "/park").body("car=1002&zone=1001"));
    let r = a.handle(&authed(Method::Get, "/receipts"));
    assert!(r.body.contains("\"op\":\"park\""));
}
#[test]
fn openapi_valid_shape() {
    let mut a = api();
    let r = a.handle(&authed(Method::Get, "/openapi.json"));
    assert_eq!(r.status, 200);
    assert!(r.body.contains("\"openapi\":\"3.0.0\""));
    assert!(r.body.contains("/park"));
    assert!(r.body.contains("bearerAuth"));
}
#[test]
fn not_found_404() {
    let mut a = api();
    let r = a.handle(&authed(Method::Get, "/nope"));
    assert_eq!(r.status, 404);
}
#[test]
fn api_port_is_8080() {
    assert_eq!(API_PORT, 8080);
}
#[test]
fn car_empty_plate_400() {
    let mut a = api();
    let r = a.handle(&authed(Method::Post, "/cars").body("plate="));
    assert_eq!(r.status, 400);
}
#[test]
fn auth_role_returned() {
    let a = api();
    let req = Request::new(Method::Get, "/zones").bearer("tok-lead");
    assert_eq!(a.auth.check(&req).unwrap(), "lead");
}
#[test]
fn parse_form_edge() {
    let m = parse_form("a=1&b=&c");
    assert_eq!(m["a"], "1");
    assert_eq!(m["b"], "");
    assert_eq!(m["c"], "");
}
#[test]
fn response_helpers() {
    assert_eq!(Response::ok("x").status, 200);
    assert_eq!(Response::created("x").status, 201);
    assert_eq!(Response::bad("x").status, 400);
    assert_eq!(Response::unauthorized().status, 401);
    assert_eq!(Response::not_found().status, 404);
}
#[test]
fn method_variants() {
    assert_ne!(Method::Get, Method::Post);
    assert_ne!(Method::Put, Method::Delete);
}

// ---- C2X-134: webui /stall + /undo contract ----

#[test]
fn stall_webui_contract_roundtrip() {
    // exact body the webui double-tap sends (index.html placeStall)
    let mut a = api();
    let r = a.handle(&authed(Method::Post, "/stall").body("angle=45&x=120&y=340"));
    assert_eq!(r.status, 201, "{}", r.body);
    assert!(r.body.contains("\"angle\":45"), "{}", r.body);
    let list = a.handle(&authed(Method::Get, "/stalls"));
    assert_eq!(list.status, 200);
    assert!(list.body.contains("\"x\":120"), "{}", list.body);
    // the placement is receipted, like every other mutation
    let rec = a.handle(&authed(Method::Get, "/receipts"));
    assert!(rec.body.contains("\"op\":\"stall\""), "{}", rec.body);
}

#[test]
fn stall_rejects_unsupported_angle() {
    let mut a = api();
    let r = a.handle(&authed(Method::Post, "/stall").body("angle=30&x=1&y=2"));
    assert_eq!(r.status, 400);
    assert!(a.stalls.is_empty());
}

#[test]
fn stall_rejects_missing_coords() {
    let mut a = api();
    let r = a.handle(&authed(Method::Post, "/stall").body("angle=45"));
    assert_eq!(r.status, 400);
    assert!(a.stalls.is_empty());
}

#[test]
fn stall_requires_auth() {
    let mut a = api();
    let r = a.handle(&Request::new(Method::Post, "/stall").body("angle=45&x=1&y=2"));
    assert_eq!(r.status, 401);
}

#[test]
fn undo_stall_removes_it() {
    let mut a = api();
    a.handle(&authed(Method::Post, "/stall").body("angle=60&x=10&y=20"));
    assert_eq!(a.stalls.len(), 1);
    let r = a.handle(&authed(Method::Post, "/undo"));
    assert_eq!(r.status, 200, "{}", r.body);
    assert!(r.body.contains("\"undone\":\"stall"), "{}", r.body);
    assert!(a.stalls.is_empty());
}

#[test]
fn undo_empty_fails_closed() {
    let mut a = api();
    let r = a.handle(&authed(Method::Post, "/undo"));
    assert_eq!(r.status, 400);
    assert!(r.body.contains("nothing to undo"), "{}", r.body);
}

#[test]
fn undo_park_releases_car() {
    let mut a = api();
    a.handle(&authed(Method::Post, "/zones").body("name=north&capacity=50"));
    // ids are sequential from 1000: zone is 1001, car is 1002
    a.handle(&authed(Method::Post, "/cars").body("plate=ABC123"));
    let p = a.handle(&authed(Method::Post, "/park").body("car=1002&zone=1001"));
    assert_eq!(p.status, 200, "{}", p.body);
    let occ = a.handle(&authed(Method::Get, "/occupancy"));
    assert!(occ.body.contains("2.00"), "{}", occ.body);
    let u = a.handle(&authed(Method::Post, "/undo"));
    assert_eq!(u.status, 200, "{}", u.body);
    assert!(u.body.contains("\"undone\":\"park car 1002\""), "{}", u.body);
    let occ2 = a.handle(&authed(Method::Get, "/occupancy"));
    assert!(occ2.body.contains("0.00"), "{}", occ2.body);
}

#[test]
fn undo_release_reparks_car() {
    let mut a = api();
    a.handle(&authed(Method::Post, "/zones").body("name=north&capacity=50"));
    a.handle(&authed(Method::Post, "/cars").body("plate=ABC123"));
    a.handle(&authed(Method::Post, "/park").body("car=1002&zone=1001"));
    let rel = a.handle(&authed(Method::Post, "/release").body("car=1002"));
    assert_eq!(rel.status, 200, "{}", rel.body);
    let u = a.handle(&authed(Method::Post, "/undo"));
    assert_eq!(u.status, 200, "{}", u.body);
    assert!(u.body.contains("\"undone\":\"release car 1002\""), "{}", u.body);
    let occ = a.handle(&authed(Method::Get, "/occupancy"));
    assert!(occ.body.contains("2.00"), "{}", occ.body);
}

#[test]
fn undo_is_lifo_across_op_kinds() {
    let mut a = api();
    a.handle(&authed(Method::Post, "/stall").body("angle=45&x=1&y=1"));
    a.handle(&authed(Method::Post, "/stall").body("angle=90&x=2&y=2"));
    let u1 = a.handle(&authed(Method::Post, "/undo"));
    assert!(u1.body.contains("stall 1002"), "{}", u1.body);
    assert_eq!(a.stalls.len(), 1);
    assert_eq!(a.stalls[0].angle, 45.0);
}
