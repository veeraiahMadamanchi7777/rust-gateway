use super::allow::Allow;
use super::distribution::{self, Distribution};
use super::time_unit::TimeUnit;
use gw_core::{ConfigError, PolicyDef};
use gw_kit::civil_time::parse_date_time;
use gw_kit::{ElementReader, RefOrValue};
use std::time::SystemTime;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuotaType {
    /// No `type`: windows aligned to the start of the time unit.
    Aligned,
    Calendar(SystemTime),
    Rolling,
    Flexi,
}

/// Which half of a shared counter this policy does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    CountAndEnforce,
    CountOnly,
    EnforceOnly,
}

/// Allow, interval and time unit: on `<Quota>` or in `<DefaultConfig>`.
#[derive(Debug, Clone, Default)]
pub struct Settings {
    pub allow: Option<Allow>,
    pub interval: Option<RefOrValue<u64>>,
    pub unit: Option<RefOrValue<TimeUnit>>,
}

pub struct QuotaConfig {
    pub name: String,
    pub kind: QuotaType,
    pub settings: Settings,
    /// `stepName` of `<UseQuotaConfigInAPIProduct>`.
    pub product_step: Option<String>,
    pub identifier: Option<String>,
    pub weight: Option<RefOrValue<u64>>,
    /// The counter's name: `<SharedName>` or the policy name.
    pub counter: String,
    pub mode: Mode,
    pub distribution: Distribution,
}

fn settings(reader: &ElementReader) -> Result<Settings, ConfigError> {
    let named = |child: &'static str, error: &'static str| {
        move |_| reader.error(child, &format!("is invalid ({error})"))
    };
    Ok(Settings {
        allow: Allow::read(reader)?,
        interval: RefOrValue::read(reader, "Interval")
            .map_err(named("Interval", "InvalidQuotaInterval"))?,
        unit: RefOrValue::read(reader, "TimeUnit")
            .map_err(named("TimeUnit", "InvalidQuotaTimeUnit"))?,
    })
}

fn kind(reader: &ElementReader) -> Result<QuotaType, ConfigError> {
    let start = reader.text("StartTime");
    let kind = match reader.attr("type") {
        None | Some("") | Some("default") => QuotaType::Aligned,
        Some("rollingwindow") => QuotaType::Rolling,
        Some("flexi") => QuotaType::Flexi,
        Some("calendar") => {
            let text = start.ok_or_else(|| reader.error("StartTime", "is required"))?;
            let problem = "is invalid (InvalidStartTime): use yyyy-MM-dd HH:mm:ss";
            let parsed = parse_date_time(text).ok_or_else(|| reader.error("StartTime", problem))?;
            return Ok(QuotaType::Calendar(parsed));
        }
        Some(other) => {
            let problem = format!("has an unsupported type `{other}` (InvalidQuotaType)");
            return Err(ConfigError::new(&reader.element().name, problem));
        }
    };
    match start {
        Some(_) => Err(reader.error("StartTime", "needs type calendar (StartTimeNotSupported)")),
        None => Ok(kind),
    }
}

fn mode(reader: &ElementReader) -> Result<Mode, ConfigError> {
    let count_only = reader.bool("CountOnly", false)?;
    let enforce_only = reader.bool("EnforceOnly", false)?;
    let shared = reader.text("SharedName").is_some();
    match (count_only, enforce_only) {
        (true, true) => Err(reader.error("CountOnly", "cannot be combined with <EnforceOnly>")),
        (true, _) | (_, true) if !shared => Err(reader.error("SharedName", "is required")),
        (true, _) => Ok(Mode::CountOnly),
        (_, true) => Ok(Mode::EnforceOnly),
        _ => Ok(Mode::CountAndEnforce),
    }
}

pub fn read(def: &PolicyDef) -> Result<QuotaConfig, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    let product = reader.child("UseQuotaConfigInAPIProduct");
    let settings = match &product {
        Some(product) => match product.child("DefaultConfig") {
            Some(defaults) => settings(&defaults)?,
            None => Settings::default(),
        },
        None => settings(&reader)?,
    };
    let identifier = reader.child("Identifier").and_then(|i| i.attr("ref"));
    let has_classes = settings.allow.as_ref().is_some_and(Allow::has_classes);
    if has_classes && identifier.is_some() {
        return Err(reader.error("Identifier", "cannot be combined with <Class>"));
    }
    let distribution = distribution::read(&reader)?;
    let literal_unit = settings.unit.as_ref().and_then(|u| u.literal_value());
    if literal_unit == Some(&TimeUnit::Second) && distribution != Distribution::Local {
        let problem = "second needs a non-distributed quota (InvalidQuotaTimeUnit)";
        return Err(reader.error("TimeUnit", problem));
    }
    Ok(QuotaConfig {
        name: def.name.clone(),
        kind: kind(&reader)?,
        settings,
        product_step: product.map(|p| p.attr("stepName").unwrap_or_default().to_string()),
        identifier: identifier.map(str::to_string),
        weight: RefOrValue::read(&reader, "MessageWeight")?,
        counter: reader.text("SharedName").unwrap_or(&def.name).to_string(),
        mode: mode(&reader)?,
        distribution,
    })
}
