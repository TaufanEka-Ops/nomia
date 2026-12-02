use serde::{Deserialize, Serialize};

/// Complete 41 FieldTypes from docs/06 §5.1 mapped to PostgreSQL & React UI widgets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FieldType {
    #[serde(rename = "Link")]
    Link,
    #[serde(rename = "Section Break")]
    SectionBreak,
    #[serde(rename = "Check")]
    Check,
    #[serde(rename = "Column Break")]
    ColumnBreak,
    #[serde(rename = "Data")]
    Data,
    #[serde(rename = "Select")]
    Select,
    #[serde(rename = "Currency")]
    Currency,
    #[serde(rename = "Float")]
    Float,
    #[serde(rename = "Table")]
    Table,
    #[serde(rename = "Date")]
    Date,
    #[serde(rename = "Int")]
    Int,
    #[serde(rename = "Tab Break")]
    TabBreak,
    #[serde(rename = "Small Text")]
    SmallText,
    #[serde(rename = "Code")]
    Code,
    #[serde(rename = "Text Editor")]
    TextEditor,
    #[serde(rename = "HTML")]
    Html,
    #[serde(rename = "Dynamic Link")]
    DynamicLink,
    #[serde(rename = "Datetime")]
    Datetime,
    #[serde(rename = "Button")]
    Button,
    #[serde(rename = "Text")]
    Text,
    #[serde(rename = "Percent")]
    Percent,
    #[serde(rename = "Read Only")]
    ReadOnly,
    #[serde(rename = "Long Text")]
    LongText,
    #[serde(rename = "Time")]
    Time,
    #[serde(rename = "Table MultiSelect")]
    TableMultiSelect,
    #[serde(rename = "Attach")]
    Attach,
    #[serde(rename = "Attach Image")]
    AttachImage,
    #[serde(rename = "JSON")]
    Json,
    #[serde(rename = "Password")]
    Password,
    #[serde(rename = "Autocomplete")]
    Autocomplete,
    #[serde(rename = "Image")]
    Image,
    #[serde(rename = "Color")]
    Color,
    #[serde(rename = "Duration")]
    Duration,
    #[serde(rename = "Icon")]
    Icon,
    #[serde(rename = "HTML Editor")]
    HtmlEditor,
    #[serde(rename = "Heading")]
    Heading,
    #[serde(rename = "Markdown Editor")]
    MarkdownEditor,
    #[serde(rename = "Vue Component")]
    VueComponent,
    #[serde(rename = "Signature")]
    Signature,
    #[serde(rename = "Barcode")]
    Barcode,
    #[serde(rename = "Geolocation")]
    Geolocation,
}

impl FieldType {
    pub const fn is_layout_only(self) -> bool {
        matches!(
            self,
            Self::SectionBreak
                | Self::ColumnBreak
                | Self::TabBreak
                | Self::Html
                | Self::Button
                | Self::Heading
                | Self::Image
                | Self::VueComponent
        )
    }

    pub const fn is_child_table(self) -> bool {
        matches!(self, Self::Table | Self::TableMultiSelect)
    }

    pub const fn is_numeric_or_bool(self) -> bool {
        matches!(
            self,
            Self::Currency | Self::Float | Self::Percent | Self::Check | Self::Int | Self::Duration
        )
    }

    /// Physical PostgreSQL column type (`None` for layout-only and child-table fields).
    pub const fn sql_column_type(self) -> Option<&'static str> {
        match self {
            Self::SectionBreak
            | Self::ColumnBreak
            | Self::TabBreak
            | Self::Html
            | Self::Button
            | Self::Heading
            | Self::Image
            | Self::VueComponent
            | Self::Table
            | Self::TableMultiSelect => None,

            Self::Link | Self::DynamicLink | Self::Select | Self::Barcode => Some("VARCHAR(140)"),
            Self::Data | Self::ReadOnly | Self::Autocomplete => Some("VARCHAR(255)"),
            Self::Check => Some("BOOLEAN NOT NULL DEFAULT FALSE"),
            Self::Currency | Self::Float => Some("NUMERIC(21,9) NOT NULL DEFAULT 0"),
            Self::Percent => Some("NUMERIC(9,4) NOT NULL DEFAULT 0"),
            Self::Int | Self::Duration => Some("BIGINT NOT NULL DEFAULT 0"),
            Self::Date => Some("DATE"),
            Self::Datetime => Some("TIMESTAMPTZ"),
            Self::Time => Some("TIME"),
            Self::Json | Self::Geolocation => Some("JSONB"),
            Self::Password => Some("BYTEA"),
            Self::Color => Some("VARCHAR(16)"),
            Self::Icon => Some("VARCHAR(64)"),
            Self::SmallText
            | Self::Code
            | Self::TextEditor
            | Self::Text
            | Self::LongText
            | Self::Attach
            | Self::AttachImage
            | Self::HtmlEditor
            | Self::MarkdownEditor
            | Self::Signature => Some("TEXT"),
        }
    }

    pub const fn ui_widget_kind(self) -> &'static str {
        match self {
            Self::Link => "link",
            Self::DynamicLink => "dynamic_link",
            Self::SectionBreak => "section_break",
            Self::ColumnBreak => "column_break",
            Self::TabBreak => "tab_break",
            Self::Check => "checkbox",
            Self::Data | Self::Autocomplete | Self::Barcode => "text",
            Self::Select => "select",
            Self::Currency => "currency",
            Self::Float => "decimal",
            Self::Percent => "percent",
            Self::Int => "integer",
            Self::Duration => "duration",
            Self::Date => "date",
            Self::Datetime => "datetime",
            Self::Time => "time",
            Self::Table => "editable_grid",
            Self::TableMultiSelect => "multiselect_grid",
            Self::SmallText | Self::Text | Self::LongText => "textarea",
            Self::Code | Self::HtmlEditor | Self::MarkdownEditor | Self::TextEditor => "rich_text",
            Self::Html | Self::VueComponent => "html_widget",
            Self::Button => "action_button",
            Self::Heading => "heading",
            Self::ReadOnly => "read_only",
            Self::Attach | Self::AttachImage | Self::Image => "attachment",
            Self::Json | Self::Geolocation => "json",
            Self::Password => "password",
            Self::Color => "color",
            Self::Icon => "icon",
            Self::Signature => "signature",
        }
    }
}
