use crate::tool_calling::{MAX_TOOL_ARGUMENT_BYTES, ToolContractError};
use serde_json::Value;

const KEYS: &[&str] = &[
    "anyOf",
    "type",
    "description",
    "properties",
    "required",
    "additionalProperties",
    "items",
    "enum",
    "minimum",
    "maximum",
    "minLength",
    "maxLength",
    "minItems",
    "maxItems",
];
const TYPES: &[&str] = &[
    "object", "array", "string", "integer", "number", "boolean", "null",
];

pub fn validate_schema(schema: &Value) -> Result<(), ToolContractError> {
    if schema.to_string().len() > MAX_TOOL_ARGUMENT_BYTES {
        return Err(ToolContractError("JSON Schema exceeds size limit"));
    }
    let mut nodes = 0;
    schema_node(schema, 0, &mut nodes)
}

fn schema_node(schema: &Value, depth: usize, nodes: &mut usize) -> Result<(), ToolContractError> {
    *nodes += 1;
    if depth > 16 || *nodes > 1024 {
        return Err(ToolContractError("JSON Schema exceeds complexity limit"));
    }
    let object = schema
        .as_object()
        .ok_or(ToolContractError("JSON Schema must be an object"))?;
    if object.keys().any(|key| !KEYS.contains(&key.as_str())) {
        return Err(ToolContractError("unsupported JSON Schema keyword"));
    }
    if let Some(branches) = object.get("anyOf") {
        let branches = branches.as_array().filter(|branches| !branches.is_empty() && branches.len() <= 8)
            .ok_or(ToolContractError("schema anyOf requires 1 to 8 alternatives"))?;
        for branch in branches {
            schema_node(branch, depth + 1, nodes)?;
        }
    }
    let kinds = match object.get("type") {
        Some(Value::String(kind)) => vec![kind.as_str()],
        Some(Value::Array(kinds)) => kinds
            .iter()
            .map(|kind| {
                kind.as_str()
                    .ok_or(ToolContractError("invalid schema type"))
            })
            .collect::<Result<Vec<_>, _>>()?,
        _ => return Err(ToolContractError("JSON Schema requires an explicit type")),
    };
    if kinds.is_empty() || kinds.iter().any(|kind| !TYPES.contains(kind)) {
        return Err(ToolContractError("unsupported JSON Schema type"));
    }
    for key in ["minimum", "maximum"] {
        if object.contains_key(key) && !kinds.contains(&"number") && !kinds.contains(&"integer") {
            return Err(ToolContractError(
                "numeric bounds require numeric schema type",
            ));
        }
        if object.get(key).is_some_and(|value| !value.is_number()) {
            return Err(ToolContractError("schema numeric bounds must be numbers"));
        }
    }
    for key in ["minLength", "maxLength", "minItems", "maxItems"] {
        let expected = if key.ends_with("Items") {
            "array"
        } else {
            "string"
        };
        if object.contains_key(key) && !kinds.contains(&expected) {
            return Err(ToolContractError("length bounds do not match schema type"));
        }
        if object
            .get(key)
            .is_some_and(|value| value.as_u64().is_none())
        {
            return Err(ToolContractError(
                "schema length bounds must be unsigned integers",
            ));
        }
    }
    for (minimum, maximum) in [
        ("minimum", "maximum"),
        ("minLength", "maxLength"),
        ("minItems", "maxItems"),
    ] {
        if let (Some(minimum), Some(maximum)) = (
            schema.get(minimum).and_then(Value::as_f64),
            schema.get(maximum).and_then(Value::as_f64),
        ) && minimum > maximum
        {
            return Err(ToolContractError("schema bounds are inverted"));
        }
    }
    if object
        .get("description")
        .is_some_and(|value| !value.is_string())
        || object
            .get("additionalProperties")
            .is_some_and(|value| !value.is_boolean())
    {
        return Err(ToolContractError(
            "unsupported schema metadata or additionalProperties",
        ));
    }
    if object
        .get("enum")
        .is_some_and(|value| value.as_array().is_none_or(Vec::is_empty))
    {
        return Err(ToolContractError("schema enum must be a nonempty array"));
    }
    if let Some(properties) = object.get("properties") {
        let properties = properties
            .as_object()
            .ok_or(ToolContractError("schema properties must be an object"))?;
        if !kinds.contains(&"object") {
            return Err(ToolContractError("properties require object type"));
        }
        for property in properties.values() {
            schema_node(property, depth + 1, nodes)?;
        }
    }
    if let Some(required) = object.get("required") {
        let required = required
            .as_array()
            .ok_or(ToolContractError("schema required must be an array"))?;
        for name in required {
            let name = name
                .as_str()
                .ok_or(ToolContractError("required property name must be text"))?;
            if schema
                .get("properties")
                .and_then(|properties| properties.get(name))
                .is_none()
            {
                return Err(ToolContractError("required property is not defined"));
            }
        }
    }
    if kinds.contains(&"array") {
        schema_node(
            schema
                .get("items")
                .ok_or(ToolContractError("array schema requires items"))?,
            depth + 1,
            nodes,
        )?;
    } else if schema.get("items").is_some() {
        return Err(ToolContractError("items require array type"));
    }
    Ok(())
}

pub fn validate_value(schema: &Value, value: &Value) -> Result<(), ToolContractError> {
    validate_schema(schema)?;
    if value.to_string().len() > MAX_TOOL_ARGUMENT_BYTES {
        return Err(ToolContractError("JSON value exceeds size limit"));
    }
    value_node(schema, value, 0)
}

fn value_node(schema: &Value, value: &Value, depth: usize) -> Result<(), ToolContractError> {
    if depth > 16 {
        return Err(ToolContractError("JSON value exceeds nesting limit"));
    }
    let matches = |kind: &str| match kind {
        "object" => value.is_object(),
        "array" => value.is_array(),
        "string" => value.is_string(),
        "integer" => value.as_f64().is_some_and(|number| number.fract() == 0.0),
        "number" => value.is_number(),
        "boolean" => value.is_boolean(),
        "null" => value.is_null(),
        _ => false,
    };
    let typed = schema["type"].as_str().map_or_else(
        || {
            schema["type"]
                .as_array()
                .is_some_and(|kinds| kinds.iter().any(|kind| kind.as_str().is_some_and(matches)))
        },
        matches,
    );
    if !typed
        || schema
            .get("enum")
            .and_then(Value::as_array)
            .is_some_and(|choices| !choices.contains(value))
    {
        return Err(ToolContractError(
            "JSON value does not match schema type or enum",
        ));
    }
    if let Some(branches) = schema.get("anyOf").and_then(Value::as_array)
        && !branches.iter().any(|branch| value_node(branch, value, depth + 1).is_ok()) {
        return Err(ToolContractError("JSON value does not match any schema alternative"));
    }
    if let Some(object) = value.as_object() {
        if schema
            .get("required")
            .and_then(Value::as_array)
            .is_some_and(|required| {
                required
                    .iter()
                    .any(|key| key.as_str().is_none_or(|key| !object.contains_key(key)))
            })
        {
            return Err(ToolContractError(
                "JSON value is missing a required property",
            ));
        }
        for (name, value) in object {
            if let Some(property) = schema
                .get("properties")
                .and_then(|properties| properties.get(name))
            {
                value_node(property, value, depth + 1)?;
            } else if schema.get("additionalProperties").and_then(Value::as_bool) == Some(false) {
                return Err(ToolContractError("JSON value contains an unknown property"));
            }
        }
    }
    if let Some(items) = value.as_array() {
        check_length(schema, "minItems", "maxItems", items.len())?;
        for value in items {
            value_node(&schema["items"], value, depth + 1)?;
        }
    }
    if let Some(value) = value.as_str() {
        check_length(schema, "minLength", "maxLength", value.chars().count())?;
    }
    if let Some(value) = value.as_f64()
        && (schema
            .get("minimum")
            .and_then(Value::as_f64)
            .is_some_and(|minimum| value < minimum)
            || schema
                .get("maximum")
                .and_then(Value::as_f64)
                .is_some_and(|maximum| value > maximum))
    {
        return Err(ToolContractError("JSON number is outside schema bounds"));
    }
    Ok(())
}

fn check_length(
    schema: &Value,
    minimum: &str,
    maximum: &str,
    count: usize,
) -> Result<(), ToolContractError> {
    if schema
        .get(minimum)
        .and_then(Value::as_u64)
        .is_some_and(|minimum| (count as u64) < minimum)
        || schema
            .get(maximum)
            .and_then(Value::as_u64)
            .is_some_and(|maximum| (count as u64) > maximum)
    {
        return Err(ToolContractError(
            "JSON value is outside schema length bounds",
        ));
    }
    Ok(())
}
