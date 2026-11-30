use super::TemplateFn;
use rand::Rng;

pub const FUNCTIONS: &[(&str, TemplateFn)] = &[
    ("createUuid", |_| uuid::Uuid::new_v4().to_string()),
    ("randomLong", random_long),
];

/// `randomLong([min[,max]])`.
fn random_long(a: &[String]) -> String {
    let bound = |i: usize, default: i64| a.get(i).and_then(|s| s.parse().ok()).unwrap_or(default);
    let (min, max) = (bound(0, 0), bound(1, i64::MAX));
    if min >= max {
        return min.to_string();
    }
    rand::thread_rng().gen_range(min..max).to_string()
}
