// Synthetic PDF encoder for software behavior contracts; never a real broker source.
pub fn fixture(account:&str,period:&str,revision:&str)->Vec<u8>{fixture_with_label("Account:",account,period,revision)}
pub fn fixture_with_label(label:&str,account:&str,period:&str,revision:&str)->Vec<u8>{
 let text=format!("BT /F1 10 Tf 30 700 Td (Interactive Brokers Activity Statement) Tj 0 -20 Td ({label} {account}) Tj 0 -20 Td (Statement Period: {period}) Tj 0 -20 Td (SYNTHETIC SOFTWARE FIXTURE ONLY {revision}) Tj ET");
 let objects=vec!["<< /Type /Catalog /Pages 2 0 R >>".to_string(),"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".into(),"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>".into(),"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".into(),format!("<< /Length {} >>\nstream\n{}\nendstream",text.len(),text)];
 let mut raw=b"%PDF-1.4\n".to_vec();let mut offsets=vec![0];
 for(i,object)in objects.iter().enumerate(){offsets.push(raw.len());raw.extend(format!("{} 0 obj\n{}\nendobj\n",i+1,object).as_bytes());}
 let xref=raw.len();raw.extend(b"xref\n0 6\n0000000000 65535 f \n");for offset in offsets.iter().skip(1){raw.extend(format!("{offset:010} 00000 n \n").as_bytes());}
 raw.extend(format!("trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n").as_bytes());raw
}
