use std::fs;
use std::path::Path;

use anyhow::Result;

use crate::core::spec::Spec;

pub struct ValidationReport {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

impl ValidationReport {
    fn valid() -> Self {
        Self {
            errors: Vec::new(),
            warnings: Vec::new(),
        }
    }

    fn error(message: impl Into<String>) -> Self {
        Self {
            errors: vec![message.into()],
            warnings: Vec::new(),
        }
    }
}

pub trait Validator {
    fn extensions(&self) -> &[&str];
    fn validate(&self, path: &Path, spec: &Spec) -> ValidationReport;
}

struct FunctionValidator {
    extensions: &'static [&'static str],
    function: fn(&Path, &Spec) -> ValidationReport,
}

impl Validator for FunctionValidator {
    fn extensions(&self) -> &[&str] {
        self.extensions
    }

    fn validate(&self, path: &Path, spec: &Spec) -> ValidationReport {
        (self.function)(path, spec)
    }
}

pub fn validate_file(extension: &str, path: &Path, spec: &Spec) -> Result<ValidationReport> {
    let validator = validators()
        .into_iter()
        .find(|validator| validator.extensions().contains(&extension))
        .ok_or_else(|| anyhow::anyhow!("no validator registered for extension {extension}"))?;
    Ok(validator.validate(path, spec))
}

fn validators() -> Vec<FunctionValidator> {
    vec![
        FunctionValidator {
            extensions: &["png", "jpg", "jpeg", "webp"],
            function: validate_image,
        },
        FunctionValidator {
            extensions: &["svg"],
            function: validate_svg,
        },
        FunctionValidator {
            extensions: &["wav", "mp3"],
            function: validate_audio,
        },
        FunctionValidator {
            extensions: &["pdf"],
            function: validate_pdf,
        },
        FunctionValidator {
            extensions: &["json"],
            function: validate_json,
        },
        FunctionValidator {
            extensions: &["txt"],
            function: validate_text,
        },
    ]
}

fn validate_image(path: &Path, spec: &Spec) -> ValidationReport {
    let reader =
        match image::ImageReader::open(path).and_then(|reader| reader.with_guessed_format()) {
            Ok(reader) => reader,
            Err(error) => {
                return ValidationReport::error(format!("image format could not be read: {error}"))
            }
        };
    let format = reader.format();
    let image = match reader.decode() {
        Ok(image) => image,
        Err(error) => {
            return ValidationReport::error(format!("image could not be decoded: {error}"))
        }
    };
    let extension = spec_extension(spec);
    let format_matches = matches!(
        (extension.as_str(), format),
        ("png", Some(image::ImageFormat::Png))
            | ("jpg", Some(image::ImageFormat::Jpeg))
            | ("jpeg", Some(image::ImageFormat::Jpeg))
            | ("webp", Some(image::ImageFormat::WebP))
    );
    if !format_matches {
        return ValidationReport::error(format!("file content does not match .{extension}"));
    }
    let mut report = ValidationReport::valid();
    if let Some(expected_format) = validation_string(spec, "format") {
        if expected_format != "none" && expected_format != "exact" && expected_format != extension {
            report
                .errors
                .push(format!("format is {extension}, expected {expected_format}"));
        }
    }
    let dimensions_mode = validation_string(spec, "dimensions").unwrap_or("exact");
    if dimensions_mode != "none" {
        if let Some(width) = requirement_u64(spec, "width") {
            let matches = if dimensions_mode == "min" {
                u64::from(image.width()) >= width
            } else {
                u64::from(image.width()) == width
            };
            if !matches {
                report.errors.push(format!(
                    "width is {}, expected {dimensions_mode} {width}",
                    image.width()
                ));
            }
        }
        if let Some(height) = requirement_u64(spec, "height") {
            let matches = if dimensions_mode == "min" {
                u64::from(image.height()) >= height
            } else {
                u64::from(image.height()) == height
            };
            if !matches {
                report.errors.push(format!(
                    "height is {}, expected {dimensions_mode} {height}",
                    image.height()
                ));
            }
        }
    }
    if let Some(transparency) = requirement_bool_value(spec, "transparency") {
        let has_alpha = image.color().has_alpha();
        if has_alpha != transparency {
            report.errors.push(format!(
                "transparency is {has_alpha}, expected {transparency}"
            ));
        }
    }
    report
}

fn validate_svg(path: &Path, spec: &Spec) -> ValidationReport {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => return ValidationReport::error(format!("SVG is not valid UTF-8: {error}")),
    };
    let document = match roxmltree::Document::parse(&text) {
        Ok(document) => document,
        Err(error) => return ValidationReport::error(format!("SVG XML is invalid: {error}")),
    };
    let root = document.root_element();
    if root.tag_name().name() != "svg" {
        return ValidationReport::error("SVG root element must be <svg>");
    }
    let mut report = ValidationReport::valid();
    if let Some(expected) = requirement_string(spec, "viewbox") {
        match root.attribute("viewBox") {
            Some(actual) if actual == expected => {}
            Some(actual) => report
                .errors
                .push(format!("SVG viewBox is {actual}, expected {expected}")),
            None => report
                .errors
                .push("SVG is missing the required viewBox attribute".to_owned()),
        }
    }
    if let Some(max_size) = requirement_u64(spec, "max_size_kb") {
        let size_kb = fs::metadata(path).map_or(0, |metadata| metadata.len().div_ceil(1024));
        if size_kb > max_size {
            report
                .errors
                .push(format!("SVG is {size_kb} KB, maximum is {max_size} KB"));
        }
    }
    report
}

fn validate_audio(path: &Path, spec: &Spec) -> ValidationReport {
    let extension = spec_extension(spec);
    if extension == "wav" {
        let reader = match hound::WavReader::open(path) {
            Ok(reader) => reader,
            Err(error) => {
                return ValidationReport::error(format!("WAV could not be read: {error}"))
            }
        };
        let spec_info = reader.spec();
        let mut report = ValidationReport::valid();
        if let Some(rate) = requirement_u64(spec, "sample_rate") {
            if u64::from(spec_info.sample_rate) != rate {
                report.errors.push(format!(
                    "sample rate is {}, expected {rate}",
                    spec_info.sample_rate
                ));
            }
        }
        if let Some(channels) = requirement_u64(spec, "channels") {
            if u64::from(spec_info.channels) != channels {
                report.errors.push(format!(
                    "channels is {}, expected {channels}",
                    spec_info.channels
                ));
            }
        }
        let duration = f64::from(reader.duration()) / f64::from(spec_info.sample_rate);
        if let Some(minimum) = requirement_f64(spec, "duration_seconds.min") {
            if duration < minimum {
                report.errors.push(format!(
                    "duration is {duration:.2} seconds, minimum is {minimum}"
                ));
            }
        }
        if let Some(maximum) = requirement_f64(spec, "duration_seconds.max") {
            if duration > maximum {
                report.errors.push(format!(
                    "duration is {duration:.2} seconds, maximum is {maximum}"
                ));
            }
        }
        return report;
    }
    match fs::read(path) {
        Ok(bytes)
            if bytes.starts_with(b"ID3")
                || (bytes.len() > 1 && bytes[0] == 0xff && bytes[1] & 0xe0 == 0xe0) =>
        {
            ValidationReport::valid()
        }
        Ok(_) => ValidationReport::error("file content does not contain an MP3 signature"),
        Err(error) => ValidationReport::error(format!("MP3 could not be read: {error}")),
    }
}

fn validate_pdf(path: &Path, spec: &Spec) -> ValidationReport {
    let document = match lopdf::Document::load(path) {
        Ok(document) => document,
        Err(error) => return ValidationReport::error(format!("PDF could not be parsed: {error}")),
    };
    let pages = document.get_pages().len() as u64;
    let mut report = ValidationReport::valid();
    if let Some(min) = requirement_u64(spec, "pages.min") {
        if pages < min {
            report
                .errors
                .push(format!("PDF has {pages} pages, minimum is {min}"));
        }
    }
    if let Some(max) = requirement_u64(spec, "pages.max") {
        if pages > max {
            report
                .errors
                .push(format!("PDF has {pages} pages, maximum is {max}"));
        }
    }
    report
}

fn validate_json(path: &Path, spec: &Spec) -> ValidationReport {
    match fs::read_to_string(path) {
        Ok(text) => match serde_json::from_str::<serde_json::Value>(&text) {
            Ok(value) => validate_json_value(value, spec),
            Err(error) => ValidationReport::error(format!("JSON is invalid: {error}")),
        },
        Err(error) => ValidationReport::error(format!("JSON is not valid UTF-8: {error}")),
    }
}

fn validate_json_value(value: serde_json::Value, spec: &Spec) -> ValidationReport {
    let Some(schema) = spec
        .frontmatter
        .requirements
        .as_ref()
        .and_then(|value| value.get("schema"))
    else {
        return ValidationReport::valid();
    };
    let Some(schema_path) = schema.as_str() else {
        return ValidationReport::valid();
    };
    let schema_text = match fs::read_to_string(schema_path) {
        Ok(text) => text,
        Err(error) => {
            return ValidationReport::error(format!("JSON schema could not be read: {error}"))
        }
    };
    let schema: serde_json::Value = match serde_json::from_str(&schema_text) {
        Ok(schema) => schema,
        Err(error) => return ValidationReport::error(format!("JSON schema is invalid: {error}")),
    };
    let mut report = ValidationReport::valid();
    if let Some(expected) = schema.get("type").and_then(serde_json::Value::as_str) {
        let actual = match &value {
            serde_json::Value::Null => "null",
            serde_json::Value::Bool(_) => "boolean",
            serde_json::Value::Number(_) => "number",
            serde_json::Value::String(_) => "string",
            serde_json::Value::Array(_) => "array",
            serde_json::Value::Object(_) => "object",
        };
        if actual != expected {
            report
                .errors
                .push(format!("JSON value is {actual}, expected {expected}"));
        }
    }
    if let Some(required) = schema.get("required").and_then(serde_json::Value::as_array) {
        if let Some(object) = value.as_object() {
            for key in required.iter().filter_map(serde_json::Value::as_str) {
                if !object.contains_key(key) {
                    report
                        .errors
                        .push(format!("JSON object is missing required field `{key}`"));
                }
            }
        }
    }
    report
}

fn validate_text(path: &Path, spec: &Spec) -> ValidationReport {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => return ValidationReport::error(format!("text is not valid UTF-8: {error}")),
    };
    let mut report = ValidationReport::valid();
    if let Some(max_size) = requirement_u64(spec, "max_size_kb") {
        let size_kb = text.len() as u64 / 1024 + u64::from(text.len() % 1024 != 0);
        if size_kb > max_size {
            report
                .errors
                .push(format!("text is {size_kb} KB, maximum is {max_size} KB"));
        }
    }
    report
}

pub fn validate_generic(path: &Path) -> ValidationReport {
    match fs::metadata(path) {
        Ok(metadata) if metadata.is_file() && metadata.len() > 0 => ValidationReport::valid(),
        Ok(_) => ValidationReport::error("file is empty or not a regular file"),
        Err(error) => ValidationReport::error(format!("file could not be inspected: {error}")),
    }
}

fn spec_extension(spec: &Spec) -> String {
    spec.frontmatter
        .output
        .filename
        .rsplit_once('.')
        .map_or_else(String::new, |(_, extension)| extension.to_ascii_lowercase())
}

fn requirement_u64(spec: &Spec, key: &str) -> Option<u64> {
    let mut value = spec.frontmatter.requirements.as_ref()?;
    for part in key.split('.') {
        value = value.get(part)?;
    }
    value.as_u64()
}

fn requirement_bool_value(spec: &Spec, key: &str) -> Option<bool> {
    spec.frontmatter
        .requirements
        .as_ref()
        .and_then(|value| value.get(key))
        .and_then(serde_yaml::Value::as_bool)
}

fn requirement_string<'a>(spec: &'a Spec, key: &str) -> Option<&'a str> {
    spec.frontmatter
        .requirements
        .as_ref()
        .and_then(|value| value.get(key))
        .and_then(serde_yaml::Value::as_str)
}

fn requirement_f64(spec: &Spec, key: &str) -> Option<f64> {
    let mut value = spec.frontmatter.requirements.as_ref()?;
    for part in key.split('.') {
        value = value.get(part)?;
    }
    value.as_f64()
}

fn validation_string<'a>(spec: &'a Spec, key: &str) -> Option<&'a str> {
    spec.frontmatter
        .validation
        .as_ref()
        .and_then(|value| value.get(key))
        .and_then(serde_yaml::Value::as_str)
}

pub fn validate_path(extension: &str, path: &Path, spec: &Spec) -> Result<ValidationReport> {
    if validators()
        .iter()
        .any(|validator| validator.extensions().contains(&extension))
    {
        validate_file(extension, path, spec)
    } else {
        Ok(validate_generic(path))
    }
}
