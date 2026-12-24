use super::Result;
use roxmltree::{Document, Node, ParsingOptions};
use serde_json::{Map, Value};

pub fn parse(raw: &str) -> Result<Value> {
    let doc = Document::parse_with_options(
        raw,
        ParsingOptions {
            allow_dtd: false,
            nodes_limit: 32_768,
            ..Default::default()
        },
    )
    .map_err(|_| "invalid or oversized HTTP XML response")?;
    let root = doc.root_element();
    let mut result = Map::new();
    result.insert(root.tag_name().name().into(), element(root, 1)?);
    Ok(Value::Object(result))
}

fn element(node: Node<'_, '_>, depth: usize) -> Result<Value> {
    if depth > 32 {
        return Err("HTTP XML nesting limit exceeded");
    }
    let mut fields = Map::new();
    for attr in node.attributes() {
        if fields
            .insert(format!("@{}", attr.name()), attr.value().into())
            .is_some()
        {
            return Err("ambiguous XML attribute");
        }
    }
    let mut text = String::new();
    for child in node.children() {
        if child.is_text() {
            text.push_str(child.text().unwrap_or_default());
        } else if child.is_element() {
            let name = child.tag_name().name();
            let value = element(child, depth + 1)?;
            match fields.get_mut(name) {
                Some(Value::Array(list)) => list.push(value),
                Some(first) => *first = Value::Array(vec![first.take(), value]),
                None => {
                    fields.insert(name.into(), value);
                }
            }
        }
    }
    let text = text.trim();
    if fields.is_empty() {
        return Ok(if text.is_empty() {
            Value::Null
        } else {
            text.into()
        });
    }
    if !text.is_empty() {
        fields.insert("#text".into(), text.into());
    }
    Ok(Value::Object(fields))
}

pub fn fault(value: &Value) -> Option<&Value> {
    value.pointer("/Envelope/Body/Fault")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn xml_preserves_repeated_fields_attributes_and_text() {
        let value = parse(r#"<r><a id="1">A &amp; B</a><a><![CDATA[<ok>]]></a><b/></r>"#).unwrap();
        assert_eq!(
            value,
            json!({"r":{"a":[{"@id":"1","#text":"A & B"},"<ok>"],"b":null}})
        );
        assert!(fault(&value).is_none());
    }

    #[test]
    fn soap_faults_ignore_prefixes() {
        for ns in [
            "http://schemas.xmlsoap.org/soap/envelope/",
            "http://www.w3.org/2003/05/soap-envelope",
        ] {
            let value = parse(&format!(r#"<s:Envelope xmlns:s="{ns}"><s:Body><s:Fault><faultstring>Denied</faultstring></s:Fault></s:Body></s:Envelope>"#)).unwrap();
            assert_eq!(fault(&value).unwrap()["faultstring"], "Denied");
        }
    }

    #[test]
    fn rejects_entities_malformed_and_deep_xml() {
        assert!(parse("<!DOCTYPE r [<!ENTITY a 'value'>]><r>&a;</r>").is_err());
        assert!(parse("<r>").is_err());
        assert!(parse(&format!("{}{}", "<r>".repeat(33), "</r>".repeat(33))).is_err());
    }
}
