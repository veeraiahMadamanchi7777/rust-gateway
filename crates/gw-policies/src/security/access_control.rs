//! AccessControl: allows or denies a request by the client's IP address.

use async_trait::async_trait;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef};
use gw_expr::Template;
use gw_kit::{variable_text, ElementReader};
use std::net::IpAddr;
use std::sync::Arc;

gw_kit::fault_catalog! { "accesscontrol" =>
    IP_DENIED_ACCESS: IPDeniedAccess, 403, "Access Denied for client ip : {0}";
    INVALID_IP_IN_VARIABLE: InvalidIPAddressInVariable, 500, "Invalid IP address in variable {0}";
}

const FAMILY: &str = "acl";

#[derive(Clone, Copy, PartialEq)]
enum Action {
    Allow,
    Deny,
}

/// Which addresses of `X-Forwarded-For` are checked.
enum BasedOn {
    All,
    First,
    Last,
}

struct MatchRule {
    action: Action,
    /// Address and mask, both message templates.
    sources: Vec<(Template, Template)>,
}

struct AccessControl {
    name: String,
    client_ip_variable: Option<String>,
    based_on: BasedOn,
    no_match: Action,
    rules: Vec<MatchRule>,
}

fn action(reader: &ElementReader, attr: &str) -> Result<Action, ConfigError> {
    match reader
        .attr(attr)
        .unwrap_or("ALLOW")
        .to_ascii_uppercase()
        .as_str()
    {
        "ALLOW" => Ok(Action::Allow),
        "DENY" => Ok(Action::Deny),
        other => Err(reader.error(attr, &format!("must be ALLOW or DENY, found `{other}`"))),
    }
}

fn rule(reader: ElementReader) -> Result<MatchRule, ConfigError> {
    let template =
        |text: &str| Template::parse(text).map_err(|e| reader.error("SourceAddress", &e.message));
    let sources = reader.children("SourceAddress").map(|source| {
        let mask = source.attr("mask").unwrap_or("32");
        Ok((template(&source.element().text)?, template(mask)?))
    });
    Ok(MatchRule {
        action: action(&reader, "action")?,
        sources: sources.collect::<Result<_, ConfigError>>()?,
    })
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    let ip_rules = reader.child("IPRules");
    let rules = ip_rules
        .iter()
        .flat_map(|r| r.children("MatchRule"))
        .map(rule);
    let based_on = match reader.text("ValidateBasedOn") {
        None | Some("X_FORWARDED_FOR_ALL_IP") => BasedOn::All,
        Some("X_FORWARDED_FOR_FIRST_IP") => BasedOn::First,
        Some("X_FORWARDED_FOR_LAST_IP") => BasedOn::Last,
        Some(other) => {
            return Err(reader.error(
                "ValidateBasedOn",
                &format!("has an unknown value `{other}`"),
            ))
        }
    };
    // Apigee does not evaluate True-Client-IP whatever this says; the value
    // is only checked.
    reader.bool("IgnoreTrueClientIPHeader", true)?;
    Ok(Arc::new(AccessControl {
        name: def.name.clone(),
        client_ip_variable: reader.text("ClientIPVariable").map(str::to_string),
        based_on,
        no_match: match &ip_rules {
            Some(ip_rules) => action(ip_rules, "noRuleMatchAction")?,
            None => Action::Allow,
        },
        rules: rules.collect::<Result<_, ConfigError>>()?,
    }))
}

/// True when `ip` is in the network `network/mask`.
fn in_network(ip: IpAddr, network: IpAddr, mask: u32) -> bool {
    let bits = |address: IpAddr| match address {
        IpAddr::V4(v4) => (u32::from(v4) as u128, 32),
        IpAddr::V6(v6) => (u128::from(v6), 128),
    };
    let ((ip, width), (network, network_width)) = (bits(ip), bits(network));
    if width != network_width || mask > width {
        return false;
    }
    let shift = width - mask;
    shift >= 128 || ip >> shift == network >> shift
}

impl AccessControl {
    /// The addresses to check; a header entry that is not an address is
    /// `None` and falls to the no-match action.
    fn addresses(&self, ctx: &mut MessageContext) -> Result<Vec<Option<IpAddr>>, Fault> {
        if let Some(variable) = &self.client_ip_variable {
            let parsed = variable_text(ctx, variable).and_then(|text| text.trim().parse().ok());
            return match parsed {
                Some(ip) => Ok(vec![Some(ip)]),
                None => Err(INVALID_IP_IN_VARIABLE.fail(ctx, FAMILY, &self.name, &[variable])),
            };
        }
        let header = ctx.request.headers.get_all("X-Forwarded-For").join(",");
        let chain = match header.is_empty() {
            true => variable_text(ctx, "client.ip").unwrap_or_default(),
            false => header,
        };
        let all: Vec<Option<IpAddr>> = chain.split(',').map(|ip| ip.trim().parse().ok()).collect();
        Ok(match self.based_on {
            BasedOn::All => all,
            BasedOn::First => all.into_iter().take(1).collect(),
            BasedOn::Last => all.into_iter().last().into_iter().collect(),
        })
    }

    fn decide(&self, ctx: &MessageContext, ip: Option<IpAddr>) -> Action {
        let matches = |(address, mask): &(Template, Template)| {
            let network = address.render(ctx).trim().parse::<IpAddr>();
            let mask = mask.render(ctx).trim().parse::<u32>();
            matches!((ip, network, mask), (Some(ip), Ok(n), Ok(m)) if in_network(ip, n, m))
        };
        let matched = self
            .rules
            .iter()
            .find(|rule| rule.sources.iter().any(matches));
        matched.map_or(self.no_match, |rule| rule.action)
    }
}

#[async_trait]
impl Policy for AccessControl {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        for ip in self.addresses(ctx)? {
            if self.decide(ctx, ip) == Action::Deny {
                let shown = ip.map(|ip| ip.to_string()).unwrap_or_default();
                return Err(IP_DENIED_ACCESS.fail(ctx, FAMILY, &self.name, &[&shown]));
            }
        }
        Ok(())
    }
}
