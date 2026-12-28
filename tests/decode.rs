use dabadoa_community::{convert, decode};

#[test]
fn industrial_examples() {
    for (row, expected) in [
        (["uint16", "AB", "253", "", "0.1", "0"], 25.3),
        (["uint16", "AB", "625", "", "0.01", "0"], 6.25),
        (["uint16", "AB", "500", "", "0.1", "-50"], 0.0),
        (["int16", "AB", "65535", "", "1", "0"], -1.0),
        (["int16", "BA", "128", "", "1", "0"], -32768.0),
        (["uint16", "BA", "0xff00", "", "1", "0"], 255.0),
    ] {
        assert_eq!(decode(row).unwrap().1, expected);
    }
}

#[test]
fn all_float_orders() {
    for (order, a, b) in [
        ("ABCD", "0x41cc", "0"),
        ("CDAB", "0", "0x41cc"),
        ("BADC", "0xcc41", "0"),
        ("DCBA", "0", "0xcc41"),
    ] {
        assert_eq!(
            decode(["float32", order, a, b, "1", "0"]).unwrap(),
            (25.5, 25.5)
        );
    }
}

#[test]
fn reject_ambiguous_or_invalid_data() {
    for row in [
        ["uint16", "AB", "65536", "", "1", "0"],
        ["int16", "AB", "-1", "", "1", "0"],
        ["uint16", "AB", "0", "0", "1", "0"],
        ["uint16", "ZZ", "1", "", "1", "0"],
        ["float32", "ABCD", "0x41cc", "", "1", "0"],
        ["float32", "ABCD", "0x7fc0", "0", "1", "0"],
        ["uint16", "AB", "1", "", "NaN", "0"],
        ["uint16", "AB", "2", "", "1e308", "0"],
    ] {
        assert!(decode(row).is_err());
    }
}

#[test]
fn csv_bom_quotes_and_crlf() {
    let data = "\u{feff}type,order,word1,word2,scale,offset\r\nuint16,AB,\"625\",,0.01,0\r\n";
    let mut output = Vec::new();
    assert_eq!(convert(data.as_bytes(), &mut output).unwrap(), 1);
    assert_eq!(output, b"record,raw,value\n1,625.0,6.25\n");
}

#[test]
fn reject_bad_csv() {
    for input in [
        "",
        "type,order,word1,word2,scale,offset\n",
        "bad,header\n1,2",
        "type,order,word1,word2,scale,offset\nuint16,AB,1,1,0",
    ] {
        assert!(convert(input.as_bytes(), std::io::sink()).is_err());
    }
}
