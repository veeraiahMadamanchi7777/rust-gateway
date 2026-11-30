use gw_expr::Condition;

/// One policy attachment: `<Step><Name/><Condition/></Step>`.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    /// The name of the policy to run.
    pub name: String,
    pub condition: Option<Condition>,
}

/// A PreFlow, PostFlow, PostClientFlow or conditional flow.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Flow {
    pub name: String,
    /// Only conditional flows have one. A conditional flow without a
    /// condition always matches, acting as the "else" of the list.
    pub condition: Option<Condition>,
    pub request: Vec<Step>,
    pub response: Vec<Step>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FaultRule {
    pub name: String,
    /// A fault rule without a condition always matches.
    pub condition: Option<Condition>,
    pub steps: Vec<Step>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct DefaultFaultRule {
    pub name: String,
    pub steps: Vec<Step>,
    /// Run even when another fault rule already ran.
    pub always_enforce: bool,
}
