// Synthetic PDF encoder for software behavior contracts; never a real broker source.
pub fn fixture(account:&str,period:&str,revision:&str)->Vec<u8>{fixture_with_label("Account:",account,period,revision)}
pub fn activity_fixture(account:&str,profit:&str)->Vec<u8>{activity_fixture_with_extra(account,profit,"")}
pub fn activity_fixture_with_extra(account:&str,profit:&str,extra:&str)->Vec<u8>{
 let lines=format!("Interactive Brokers Activity Statement\nOctober 1, 2026 - October 31, 2026\nAccount\n{account}\nBase Currency\nUSD\nNet Asset Value\nTotal\nLong\nShort\nTotal\nChange\nCash\n10\n15\n0\n15\n5\nStock\n90\n98\n0\n98\n8\nTotal\n100\n113\n0\n113\n13\nTime Weighted Rate of Return\n{profit}%\nChange in NAV\nMark-to-Market Performance Summary\nStocks\nABC\n1\n1\n90\n98\n8\n0\n0\n0\n8\nOpen Positions\nStocks\nUSD\nABC\n1\n1\n90\n90\n98\n98\n8\nForex Balances");
 let lines=format!("{lines}\n{extra}");
 let text=lines.lines().map(|line|format!("({line}) Tj T* ")).collect::<String>();
 let stream=format!("BT /F1 10 Tf 10 TL 30 700 Td {text} ET");
 let objects=vec!["<< /Type /Catalog /Pages 2 0 R >>".to_string(),"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".into(),"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>".into(),"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".into(),format!("<< /Length {} >>\nstream\n{}\nendstream",stream.len(),stream)];
 let mut raw=b"%PDF-1.4\n".to_vec();let mut offsets=vec![0];for(i,o)in objects.iter().enumerate(){offsets.push(raw.len());raw.extend(format!("{} 0 obj\n{}\nendobj\n",i+1,o).as_bytes());}let xref=raw.len();raw.extend(b"xref\n0 6\n0000000000 65535 f \n");for offset in offsets.iter().skip(1){raw.extend(format!("{offset:010} 00000 n \n").as_bytes());}raw.extend(format!("trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n").as_bytes());raw
}
pub fn fixture_with_label(label:&str,account:&str,period:&str,revision:&str)->Vec<u8>{
 let text=format!("BT /F1 10 Tf 30 700 Td (Interactive Brokers Activity Statement) Tj 0 -20 Td ({label} {account}) Tj 0 -20 Td (Statement Period: {period}) Tj 0 -20 Td (SYNTHETIC SOFTWARE FIXTURE ONLY {revision}) Tj ET");
 let objects=vec!["<< /Type /Catalog /Pages 2 0 R >>".to_string(),"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".into(),"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>".into(),"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".into(),format!("<< /Length {} >>\nstream\n{}\nendstream",text.len(),text)];
 let mut raw=b"%PDF-1.4\n".to_vec();let mut offsets=vec![0];
 for(i,object)in objects.iter().enumerate(){offsets.push(raw.len());raw.extend(format!("{} 0 obj\n{}\nendobj\n",i+1,object).as_bytes());}
 let xref=raw.len();raw.extend(b"xref\n0 6\n0000000000 65535 f \n");for offset in offsets.iter().skip(1){raw.extend(format!("{offset:010} 00000 n \n").as_bytes());}
 raw.extend(format!("trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n").as_bytes());raw
}
