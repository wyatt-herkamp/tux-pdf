//! Conversion of date-times into PDF date strings (PDF 32000-1:2008 §7.9.4).
use jiff::ZonedDateTime;
use tux_pdf_low::types::Object;

/// Formats as a PDF date string: `D:YYYYMMDDHHmmSS+HH'mm`.
///
/// jiff's `%z` variants can't emit the `'` separator PDF requires, so the offset is built by hand.
pub fn format_pdf_date(date_time: &ZonedDateTime) -> String {
    let offset_seconds = date_time.offset().seconds();
    let sign = if offset_seconds < 0 { '-' } else { '+' };
    let offset_minutes = offset_seconds.unsigned_abs() / 60;
    format!(
        "{}{sign}{:02}'{:02}",
        date_time.strftime("D:%Y%m%d%H%M%S"),
        offset_minutes / 60,
        offset_minutes % 60
    )
}
/// A date-time that can be written into a PDF, such as in the document info dictionary.
pub trait PdfDateTimeType {
    /// Formats as a PDF date string: `D:YYYYMMDDHHmmSS+HH'mm`.
    fn format_pdf_date_time(&self) -> String;

    /// Formats as a PDF date string wrapped in a string literal object.
    fn format_into_object(&self) -> Object {
        Object::string_literal_owned(self.format_pdf_date_time())
    }
}
impl PdfDateTimeType for ZonedDateTime {
    fn format_pdf_date_time(&self) -> String {
        format_pdf_date(self)
    }
}
#[cfg(test)]
mod tests {
    use jiff::{
        Timestamp, ZonedDateTime,
        tz::{TimeZone, offset},
    };

    #[test]
    fn print_tests() {
        let now = ZonedDateTime::now();
        let result = super::format_pdf_date(&now);
        println!("Result: {:?}", result);
    }
    #[test]
    fn test() {
        let timestamp = Timestamp::from_second(1734362989).unwrap();

        let utc = timestamp.to_zoned_datetime(TimeZone::UTC);
        assert_eq!(super::format_pdf_date(&utc), "D:20241216152949+00'00");

        let eastern = timestamp.to_zoned_datetime(TimeZone::fixed(offset(-5)));
        assert_eq!(super::format_pdf_date(&eastern), "D:20241216102949-05'00");
    }
}
