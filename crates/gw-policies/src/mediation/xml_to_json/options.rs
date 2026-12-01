use gw_core::ConfigError;
use gw_kit::ElementReader;

/// The `<Options>` of XMLToJSON, or the options a `<Format>` stands for.
#[derive(Default)]
pub struct Options {
    pub recognize_number: bool,
    pub recognize_boolean: bool,
    pub recognize_null: bool,
    pub null_value: Option<String>,
    pub namespace_block: Option<String>,
    pub default_namespace_node: Option<String>,
    pub namespace_separator: Option<String>,
    pub text_always_as_property: bool,
    pub text_node: String,
    pub attribute_block: Option<String>,
    pub attribute_prefix: String,
    pub output_prefix: String,
    pub output_suffix: String,
    pub strip_levels: usize,
    /// Element paths that always become arrays, with their `unwrap` flag.
    pub arrays: Vec<(String, bool)>,
}

impl Options {
    pub fn parse(policy: ElementReader<'_>) -> Result<Self, ConfigError> {
        let has_options = policy
            .child("Options")
            .is_some_and(|o| !o.element().children.is_empty());
        match (policy.text("Format"), policy.child("Options")) {
            (Some(_), _) if has_options => Err(policy.error(
                "Format",
                "cannot be used together with <Options> (EitherOptionOrFormat)",
            )),
            (Some(format), _) => Self::format(format).ok_or_else(|| {
                let known = "xml.com, yahoo, google, badgerFish";
                let problem = format!("UnknownFormat: `{format}` is not one of {known}");
                policy.error("Format", &problem)
            }),
            (None, Some(options)) => Self::explicit(options)?.checked(options),
            (None, None) => Err(ConfigError::new(
                policy.attr("name").unwrap_or_default(),
                "EitherOptionOrFormat: one of <Options> or <Format> is required in <XMLToJSON>",
            )),
        }
    }

    /// `<NamespaceBlockName>` needs the two other namespace elements.
    fn checked(self, options: ElementReader<'_>) -> Result<Self, ConfigError> {
        let both = self.default_namespace_node.is_some() && self.namespace_separator.is_some();
        match self.namespace_block.is_some() && !both {
            true => Err(options.error(
                "NamespaceBlockName",
                "needs <DefaultNamespaceNodeName> and <NamespaceSeparator> as well",
            )),
            false => Ok(self),
        }
    }

    fn explicit(o: ElementReader<'_>) -> Result<Self, ConfigError> {
        let text = |name: &str| o.text(name).map(str::to_string);
        let arrays = o.child("TreatAsArray").into_iter().flat_map(|t| {
            let paths = t.element().children_named("Path");
            paths.map(|p| {
                (
                    p.text.trim_matches('/').to_string(),
                    p.bool_attr("unwrap", false),
                )
            })
        });
        Ok(Options {
            recognize_number: o.bool("RecognizeNumber", false)?,
            recognize_boolean: o.bool("RecognizeBoolean", false)?,
            recognize_null: o.bool("RecognizeNull", false)?,
            null_value: text("NullValue"),
            namespace_block: text("NamespaceBlockName"),
            default_namespace_node: text("DefaultNamespaceNodeName"),
            namespace_separator: text("NamespaceSeparator"),
            text_always_as_property: o.bool("TextAlwaysAsProperty", false)?,
            text_node: text("TextNodeName").unwrap_or_default(),
            attribute_block: text("AttributeBlockName"),
            attribute_prefix: text("AttributePrefix").unwrap_or_default(),
            output_prefix: text("OutputPrefix").unwrap_or_default(),
            output_suffix: text("OutputSuffix").unwrap_or_default(),
            strip_levels: o.integer("StripLevels")?.unwrap_or(0).max(0) as usize,
            arrays: arrays.collect(),
        })
    }

    /// The predefined formats, as the policy reference defines them.
    fn format(name: &str) -> Option<Self> {
        let some = |text: &str| Some(text.to_string());
        let mut o = Options::default();
        match name {
            "xml.com" => {
                o.recognize_null = true;
                o.text_node = "#text".into();
                o.attribute_prefix = "@".into();
            }
            "yahoo" => {
                o.recognize_number = true;
                o.text_node = "content".into();
            }
            "google" => {
                o.text_node = "$t".into();
                o.namespace_separator = some("$");
                o.text_always_as_property = true;
            }
            "badgerFish" => {
                o.text_node = "$".into();
                o.text_always_as_property = true;
                o.attribute_prefix = "@".into();
                o.namespace_separator = some(":");
                o.namespace_block = some("@xmlns");
                o.default_namespace_node = some("$");
            }
            _ => return None,
        }
        Some(o)
    }
}
