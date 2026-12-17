//! Base64 encoding of vectors. This file is custom code: the generator doesn't produce it.
//!
//! Writes send each vector as a base64 string of its elements as little-endian `f32`s instead of as a JSON
//! array of numbers, like the Python SDK. That's less than half the size, and faster for the API to parse. The
//! API takes this encoding for every vector type, including `f16` and `i8` ones.
//!
//! Reads aren't decoded automatically: query results have arrays of numbers unless `vector_encoding` is
//! `base64`, in which case the API encodes the elements in the vector's own type rather than as `f32`s. Decode
//! those with [`decode_vector`] or [`Vector::to_f32s`], given the vector's [`VectorDtype`].

use std::collections::BTreeMap;

use serde_json::Value;

use crate::resources::namespaces::WriteBody;
use crate::types::{Ann, AttributeSchema, Columns, ColumnsVector, Row, Vector};

impl WriteBody {
    /// Hooks writes (see `BeforeSend` in `transport.rs`) to encode their vectors.
    pub(crate) fn before_send(&mut self) {
        encode_upserts(
            self.schema.as_ref(),
            self.upsert_rows.as_mut(),
            self.upsert_columns.as_mut(),
        );
    }
}

/// Base64-encodes the vectors that a write upserts: the `vector` attribute, and any other attribute that the
/// write's `schema` gives an ANN index, except for vector arrays (`[]` types), which don't take base64 yet.
fn encode_upserts(
    schema: Option<&BTreeMap<String, AttributeSchema>>,
    rows: Option<&mut Vec<Row>>,
    columns: Option<&mut Columns>,
) {
    let mut attributes = vec!["vector"];
    attributes.extend(
        schema
            .into_iter()
            .flatten()
            .filter(|(_, schema)| is_vector(schema))
            .map(|(name, _)| name.as_str()),
    );

    for row in rows.into_iter().flatten() {
        if let Some(vector) = &mut row.vector {
            encode_vector(vector);
        }
        for (name, value) in &mut row.extra {
            if attributes.contains(&name.as_str()) {
                encode_value(value);
            }
        }
    }

    if let Some(columns) = columns {
        // A single vector for the whole column has every document's elements back to back, which the API only
        // takes as an array of numbers.
        if let Some(ColumnsVector::Array(vectors)) = &mut columns.vector {
            vectors.iter_mut().for_each(encode_vector);
        }
        for (name, values) in &mut columns.extra {
            if attributes.contains(&name.as_str()) {
                values.iter_mut().for_each(encode_value);
            }
        }
    }
}

fn is_vector(schema: &AttributeSchema) -> bool {
    let AttributeSchema::Config(config) = schema else {
        return false;
    };
    !config.r#type.starts_with("[]")
        && config
            .ann
            .as_ref()
            .is_some_and(|ann| !matches!(ann, Ann::Bool(false)))
}

fn encode_vector(vector: &mut Vector) {
    if let Vector::Array(elements) = vector {
        if !elements.is_empty() {
            *vector = Vector::String(encode(elements));
        }
    }
}

/// Encodes a value that's an array of numbers, leaving anything else, like `null`, as it is.
fn encode_value(value: &mut Value) {
    let Value::Array(elements) = value else {
        return;
    };
    if elements.is_empty() {
        return;
    }
    let elements: Option<Vec<f32>> = elements
        .iter()
        .map(|element| element.as_f64().map(|element| element as f32))
        .collect();
    if let Some(elements) = elements {
        *value = Value::String(encode(&elements));
    }
}

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Encodes elements as standard, padded base64 of their little-endian bytes.
fn encode(elements: &[f32]) -> String {
    let bytes: Vec<u8> = elements
        .iter()
        .flat_map(|element| element.to_le_bytes())
        .collect();
    encode_bytes(&bytes)
}

/// Encodes bytes as standard, padded base64.
fn encode_bytes(bytes: &[u8]) -> String {
    let mut encoded = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let byte = |i: usize| u32::from(chunk.get(i).copied().unwrap_or(0));
        let group = (byte(0) << 16) | (byte(1) << 8) | byte(2);
        for i in 0..4 {
            if i <= chunk.len() {
                encoded.push(char::from(
                    ALPHABET[((group >> (18 - 6 * i)) & 63) as usize],
                ));
            } else {
                encoded.push('=');
            }
        }
    }
    encoded
}

/// The element type of a vector, which determines how the API encodes it in base64 when a query sets
/// `vector_encoding` to `base64`. It's the type in the attribute's schema, like `f16` in `[512]f16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum VectorDtype {
    /// 32-bit floats, encoded as 4 little-endian bytes each.
    F32,
    /// 16-bit (IEEE 754 half precision) floats, encoded as 2 little-endian bytes each.
    F16,
    /// 8-bit signed integers, encoded as 1 byte each.
    I8,
}

impl VectorDtype {
    fn width(self) -> usize {
        match self {
            Self::F32 => 4,
            Self::F16 => 2,
            Self::I8 => 1,
        }
    }
}

impl std::fmt::Display for VectorDtype {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::F32 => "f32",
            Self::F16 => "f16",
            Self::I8 => "i8",
        })
    }
}

/// An error decoding a vector with [`decode_vector`] or [`Vector::to_f32s`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum DecodeVectorError {
    /// The string has a character that isn't in the standard base64 alphabet, or padding before its end.
    #[error("invalid base64 character {character:?} at offset {offset}")]
    InvalidCharacter {
        /// The invalid character.
        character: char,
        /// Its byte offset in the string.
        offset: usize,
    },
    /// The string's length isn't possible for base64.
    #[error("invalid base64 length {0}")]
    InvalidLength(usize),
    /// The decoded bytes don't divide into whole elements of the vector's type.
    #[error("{len} bytes isn't a whole number of {dtype} elements")]
    PartialElement {
        /// The number of decoded bytes.
        len: usize,
        /// The vector's type.
        dtype: VectorDtype,
    },
    /// The vector is neither a base64 string nor an array of numbers.
    #[error("vector is neither a base64 string nor an array of numbers")]
    NotAVector,
}

/// Decodes a vector that the API returned as base64, because the query set `vector_encoding` to `base64`, into
/// `f32`s. The API encodes each element in the vector's own type, so `dtype` must be the vector attribute's
/// element type from its schema. Takes standard base64, with or without padding.
///
/// `f16` and `i8` decoding matches the API's current output for those types, which encodes them at their own
/// widths rather than as `f32`s.
///
/// The `vector` attribute of query results is a [`Vector`], which [`Vector::to_f32s`] decodes. Other vector
/// attributes are strings in [`Row::extra`](crate::types::Row::extra), which this decodes directly.
///
/// ```
/// use turbopuffer::{VectorDtype, decode_vector};
///
/// assert_eq!(decode_vector("AACAPwAAAEA=", VectorDtype::F32).unwrap(), [1.0, 2.0]);
/// assert_eq!(decode_vector("AXs", VectorDtype::I8).unwrap(), [1.0, 123.0]);
/// ```
pub fn decode_vector(encoded: &str, dtype: VectorDtype) -> Result<Vec<f32>, DecodeVectorError> {
    let bytes = decode(encoded)?;
    if bytes.len() % dtype.width() != 0 {
        return Err(DecodeVectorError::PartialElement {
            len: bytes.len(),
            dtype,
        });
    }
    Ok(match dtype {
        VectorDtype::F32 => bytes
            .chunks_exact(4)
            .map(|chunk| f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
            .collect(),
        VectorDtype::F16 => bytes
            .chunks_exact(2)
            .map(|chunk| f16_to_f32(u16::from_le_bytes([chunk[0], chunk[1]])))
            .collect(),
        VectorDtype::I8 => bytes.iter().map(|&byte| f32::from(byte as i8)).collect(),
    })
}

impl Vector {
    /// The vector's elements as `f32`s, decoding them if the API returned them as base64 because the query set
    /// `vector_encoding` to `base64`. `dtype` is the vector's element type from its schema, which determines
    /// how the API encoded it. It's ignored for an array of numbers.
    pub fn to_f32s(&self, dtype: VectorDtype) -> Result<Vec<f32>, DecodeVectorError> {
        match self {
            Self::String(encoded) => decode_vector(encoded, dtype),
            Self::Array(elements) => Ok(elements.clone()),
            Self::Other(_) => Err(DecodeVectorError::NotAVector),
        }
    }
}

/// Decodes standard base64, with or without padding.
fn decode(encoded: &str) -> Result<Vec<u8>, DecodeVectorError> {
    let unpadded = encoded.trim_end_matches('=');
    let padding = encoded.len() - unpadded.len();
    if unpadded.len() % 4 == 1 || padding > 2 || (padding > 0 && encoded.len() % 4 != 0) {
        return Err(DecodeVectorError::InvalidLength(encoded.len()));
    }

    let mut decoded = Vec::with_capacity(unpadded.len() * 3 / 4);
    for (index, chunk) in unpadded.as_bytes().chunks(4).enumerate() {
        let mut group = 0u32;
        for (i, &byte) in chunk.iter().enumerate() {
            let Some(sextet) = sextet(byte) else {
                // Non-ASCII characters start with a byte that's never in the alphabet, so this is a character
                // boundary.
                let offset = index * 4 + i;
                return Err(DecodeVectorError::InvalidCharacter {
                    character: encoded[offset..].chars().next().unwrap_or_default(),
                    offset,
                });
            };
            group |= u32::from(sextet) << (18 - 6 * i);
        }
        decoded.extend_from_slice(&group.to_be_bytes()[1..chunk.len()]);
    }
    Ok(decoded)
}

fn sextet(byte: u8) -> Option<u8> {
    match byte {
        b'A'..=b'Z' => Some(byte - b'A'),
        b'a'..=b'z' => Some(byte - b'a' + 26),
        b'0'..=b'9' => Some(byte - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

/// Converts the bits of an IEEE 754 half-precision float to an `f32`, which represents every half exactly.
fn f16_to_f32(bits: u16) -> f32 {
    let sign = u32::from(bits >> 15) << 31;
    let exponent = u32::from((bits >> 10) & 0x1f);
    let mantissa = u32::from(bits & 0x3ff);
    let magnitude = match exponent {
        // Zero or subnormal: the mantissa times 2^-24, which is exact.
        0 => (mantissa as f32 / 16_777_216.0).to_bits(),
        // Infinity or NaN.
        0x1f => 0x7f80_0000 | (mantissa << 13),
        // Normal: rebias the exponent from 15 to 127.
        _ => ((exponent + 112) << 23) | (mantissa << 13),
    };
    f32::from_bits(sign | magnitude)
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use wiremock::matchers::{body_json, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;
    use crate::Client;
    use crate::types::AttributeSchemaConfig;

    #[test]
    fn encodes_base64() {
        // Same as the Python SDK's `b64encode_vector`.
        assert_eq!(encode(&[0.5, -1.25, 3.0]), "AAAAPwAAoL8AAEBA");
        assert_eq!(encode(&[1.0]), "AACAPw==");
        assert_eq!(encode(&[1.0, 2.0]), "AACAPwAAAEA=");
        assert_eq!(encode(&[]), "");
    }

    #[test]
    fn encodes_upserted_rows() {
        let schema = BTreeMap::from([
            (
                "image".to_owned(),
                AttributeSchemaConfig::new("[2]f16").ann(true).into(),
            ),
            (
                "ignored".to_owned(),
                AttributeSchemaConfig::new("[2]f32").ann(false).into(),
            ),
            (
                "tags".to_owned(),
                AttributeSchemaConfig::new("[][2]f32").ann(true).into(),
            ),
            ("title".to_owned(), "string".into()),
        ]);
        let mut rows = vec![
            Row::new(1)
                .vector([1.0, 2.0])
                .insert("image", [5, -12, 100])
                .insert("ignored", [1.0, 2.0])
                .insert("tags", [[1.0, 2.0]])
                .insert("title", "Overnight oats"),
            Row::new(2)
                .vector(Vec::<f32>::new())
                .insert("image", Value::Null),
            Row::new(3).vector("AACAPwAAAEA="),
        ];
        encode_upserts(Some(&schema), Some(&mut rows), None);

        assert_eq!(
            serde_json::to_value(&rows).unwrap(),
            json!([
                {
                    "id": 1,
                    "vector": "AACAPwAAAEA=",
                    "image": "AACgQAAAQMEAAMhC",
                    "ignored": [1.0, 2.0],
                    "tags": [[1.0, 2.0]],
                    "title": "Overnight oats",
                },
                { "id": 2, "vector": [], "image": null },
                { "id": 3, "vector": "AACAPwAAAEA=" },
            ])
        );
    }

    #[test]
    fn encodes_upserted_columns() {
        let schema = BTreeMap::from([(
            "image".to_owned(),
            AttributeSchemaConfig::new("[2]f32").ann(true).into(),
        )]);
        let mut columns = Columns::new([1, 2])
            .vector(vec![vec![1.0, 2.0], vec![3.0, 4.0]])
            .insert("image", [json!([1.0, 2.0]), Value::Null])
            .insert("views", [1, 2]);
        encode_upserts(Some(&schema), None, Some(&mut columns));
        assert_eq!(
            serde_json::to_value(&columns).unwrap(),
            json!({
                "id": [1, 2],
                "vector": ["AACAPwAAAEA=", "AABAQAAAgEA="],
                "image": ["AACAPwAAAEA=", null],
                "views": [1, 2],
            })
        );

        // A single vector for the whole column is left as numbers.
        let mut columns = Columns::new([1, 2]).vector(Vector::from([1.0, 2.0, 3.0, 4.0]));
        encode_upserts(None, None, Some(&mut columns));
        assert_eq!(
            serde_json::to_value(&columns).unwrap(),
            json!({ "id": [1, 2], "vector": [1.0, 2.0, 3.0, 4.0] })
        );
    }

    #[test]
    fn decodes_f32() {
        for elements in [
            vec![],
            vec![1.0],
            vec![1.0, 2.0],
            vec![0.5, -1.25, 3.0, f32::MAX, f32::MIN_POSITIVE],
        ] {
            let encoded = encode(&elements);
            assert_eq!(decode_vector(&encoded, VectorDtype::F32).unwrap(), elements);
            // Without padding, too.
            assert_eq!(
                decode_vector(encoded.trim_end_matches('='), VectorDtype::F32).unwrap(),
                elements
            );
        }
    }

    #[test]
    fn decodes_f16() {
        // 1.0, -2.0, 0.5, 65504 (the largest half), 2^-24 (the smallest subnormal), -0.0, infinity.
        let bytes: Vec<u8> = [0x3c00u16, 0xc000, 0x3800, 0x7bff, 0x0001, 0x8000, 0x7c00]
            .iter()
            .flat_map(|bits| bits.to_le_bytes())
            .collect();
        let decoded = decode_vector(&encode_bytes(&bytes), VectorDtype::F16).unwrap();
        assert_eq!(
            decoded,
            [
                1.0,
                -2.0,
                0.5,
                65504.0,
                1.0 / 16_777_216.0,
                -0.0,
                f32::INFINITY
            ]
        );
        assert!(decoded[5].is_sign_negative());

        let nan = decode_vector(&encode_bytes(&0x7e00u16.to_le_bytes()), VectorDtype::F16).unwrap();
        assert!(nan[0].is_nan());
    }

    #[test]
    fn decodes_i8() {
        let bytes = [0u8, 1, 127, 0x80, 0xff];
        let encoded = encode_bytes(&bytes);
        assert_eq!(encoded, "AAF/gP8=");
        let expected = [0.0, 1.0, 127.0, -128.0, -1.0];
        assert_eq!(decode_vector(&encoded, VectorDtype::I8).unwrap(), expected);
        assert_eq!(decode_vector("AAF/gP8", VectorDtype::I8).unwrap(), expected);
    }

    #[test]
    fn rejects_invalid_base64() {
        assert_eq!(
            decode_vector("AAC*Pw==", VectorDtype::F32),
            Err(DecodeVectorError::InvalidCharacter {
                character: '*',
                offset: 3
            })
        );
        assert_eq!(
            decode_vector("AA=APw==", VectorDtype::F32),
            Err(DecodeVectorError::InvalidCharacter {
                character: '=',
                offset: 2
            })
        );
        assert_eq!(
            decode_vector("AAAAAé", VectorDtype::F32),
            Err(DecodeVectorError::InvalidCharacter {
                character: 'é',
                offset: 5
            })
        );
        assert_eq!(
            decode_vector("AACAP", VectorDtype::F32),
            Err(DecodeVectorError::InvalidLength(5))
        );
        assert_eq!(
            decode_vector("AACAPw=", VectorDtype::F32),
            Err(DecodeVectorError::InvalidLength(7))
        );
        assert_eq!(
            decode_vector("AA===", VectorDtype::F32),
            Err(DecodeVectorError::InvalidLength(5))
        );
        // Three bytes, which isn't whole `f32`s or `f16`s.
        assert_eq!(
            decode_vector("AAAA", VectorDtype::F16),
            Err(DecodeVectorError::PartialElement {
                len: 3,
                dtype: VectorDtype::F16
            })
        );
    }

    #[test]
    fn decodes_query_rows() {
        let row: Row = serde_json::from_value(json!({
            "id": 1,
            "vector": "AACAPwAAAEA=",
            "image": "AXs=",
        }))
        .unwrap();
        assert_eq!(
            row.vector.unwrap().to_f32s(VectorDtype::F32).unwrap(),
            [1.0, 2.0]
        );
        assert_eq!(
            decode_vector(row.extra["image"].as_str().unwrap(), VectorDtype::I8).unwrap(),
            [1.0, 123.0]
        );

        // Arrays of numbers come back as they are.
        assert_eq!(
            Vector::from([1.0, 2.0]).to_f32s(VectorDtype::F16).unwrap(),
            [1.0, 2.0]
        );
        assert_eq!(
            Vector::Other(json!(true)).to_f32s(VectorDtype::F32),
            Err(DecodeVectorError::NotAVector)
        );
    }

    #[tokio::test]
    async fn writes_send_base64_vectors() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v2/namespaces/ns"))
            .and(body_json(json!({
                "upsert_rows": [{ "id": 1, "vector": "AACAPwAAAEA=" }],
                "patch_rows": [{ "id": 2, "vector": [1.0, 2.0] }],
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "billing": {
                    "billable_logical_bytes_written": 0,
                    "query": { "billable_logical_bytes_queried": 0, "billable_logical_bytes_returned": 0 },
                },
                "message": "OK",
                "rows_affected": 1,
            })))
            .expect(1)
            .mount(&server)
            .await;
        let client = Client::builder()
            .api_key("test-api-key")
            .base_url(server.uri())
            .max_retries(0)
            .build()
            .unwrap();

        client
            .namespace("ns")
            .write()
            .upsert_rows([Row::new(1).vector([1.0, 2.0])])
            .patch_rows([Row::new(2).vector([1.0, 2.0])])
            .send()
            .await
            .unwrap();
    }
}
