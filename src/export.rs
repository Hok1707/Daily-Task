use crate::{
    model::Ticket,
    store::Result,
    views::{COLUMNS, cells},
};
use std::io::Write;

pub fn write_csv(mut output: impl Write, rows: &[&Ticket]) -> Result<()> {
    output.write_all(b"\xef\xbb\xbf")?;
    let mut writer = csv::Writer::from_writer(output);
    writer.write_record(COLUMNS)?;
    for ticket in rows {
        let mut row = cells(ticket);
        for index in [0, 1, 3, 9] {
            let text = &mut row[index];
            if text.starts_with(['\r', '\n', '\t'])
                || text.trim_start().starts_with(['=', '+', '-', '@'])
            {
                text.insert(0, '\'');
            }
        }
        writer.write_record(row)?;
    }
    writer.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exports_headers_safe_text_and_multiline_cells() {
        let mut ticket = Ticket::new(1, chrono::Local::now().date_naive());
        ticket.id = "=ID".into();
        ticket.remark = "Test, \"quote\"\nNext line".into();
        let mut data = Vec::new();
        write_csv(&mut data, &[&ticket]).unwrap();
        assert_eq!(&data[..3], b"\xef\xbb\xbf");
        let mut reader = csv::Reader::from_reader(&data[3..]);
        assert_eq!(
            reader.headers().unwrap().iter().collect::<Vec<_>>(),
            COLUMNS
        );
        let row = reader.records().next().unwrap().unwrap();
        assert_eq!(&row[0], "'=ID");
        assert_eq!(&row[9], ticket.remark);
    }
}
