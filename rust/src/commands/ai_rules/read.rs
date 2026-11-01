use super::*;
pub fn read<'a>(text: &'a [u8], rules: &mut Rules<'a>) -> Result<(), Refused> {
    *rules = Rules::new(text);
    let mut reader = Reader::new(text);
    let mut at = 0;
    let mut line = 1;
    let mut column = 1;
    loop {
        let (token, next_line, next_column) = reader.scan(at, line, column)?;
        if token.kind == KIND_END {
            break;
        }
        at = token.next;
        line = next_line;
        column = next_column;
    }
    reader.expect(KIND_WORD, Some("provider"))?;
    let provider = reader.expect(KIND_NAME, None)?;
    rules.provider = (provider.start, provider.end);
    reader.expect(KIND_NEWLINE, None)?;
    if reader.at_word(&["solve"])? {
        reader.take()?;
        let token = reader.peek(0)?;
        rules.solve = match reader.days()? {
            Some(mask) => mask,
            None => {
                return Err(refuse_at(
                    token.line,
                    token.column,
                    "expected a day or a run of days after solve, found ",
                    show_of(&token),
                    "",
                    Show::Nothing,
                ));
            }
        };
        reader.expect(KIND_NEWLINE, None)?;
    }
    reader.expect(KIND_WORD, Some("rules"))?;
    reader.expect(KIND_LBRACE, None)?;
    reader.expect(KIND_NEWLINE, None)?;
    while reader.peek(0)?.kind != KIND_RBRACE {
        reader.rule(rules)?;
    }
    reader.expect(KIND_RBRACE, None)?;
    reader.expect(KIND_NEWLINE, None)?;
    while reader.peek(0)?.kind != KIND_END {
        if reader.at_word(&["service_user"])? {
            reader.service_user(rules)?;
        } else if reader.at_word(&["care_worker"])? {
            reader.care_worker(rules)?;
        } else {
            let token = reader.peek(0)?;
            return Err(refuse_at(
                token.line,
                token.column,
                "expected service_user or care_worker, found ",
                show_of(&token),
                "",
                Show::Nothing,
            ));
        }
    }
    for index in 0..reader.carer_ref_count {
        let (start, end, line, column) = reader.carer_refs[index];
        if !(0..rules.staff_count).any(|staff| rules.same(rules.staffs[staff].name, (start, end))) {
            return Err(refuse_at(
                line,
                column,
                "a care worker nobody declares: ",
                Show::Quoted(start, end),
                "",
                Show::Nothing,
            ));
        }
    }
    for index in 0..reader.user_ref_count {
        let (start, end, line, column) = reader.user_refs[index];
        if !(0..rules.user_count).any(|user| rules.same(rules.users[user].name, (start, end))) {
            return Err(refuse_at(
                line,
                column,
                "a service user nobody declares: ",
                Show::Quoted(start, end),
                "",
                Show::Nothing,
            ));
        }
    }
    for rule in CORE {
        if !rules.present[rule] {
            return Err(refuse_file(
                "the rules have no ",
                Show::Nothing,
                RULE_LOWER[rule],
            ));
        }
    }
    if rules.pairing && !rules.present[RULE_PAIRS] {
        return Err(refuse_file(
            "pairing is given but the rules have no pairs",
            Show::Nothing,
            "",
        ));
    }
    for index in 0..rules.staff_count {
        let staff = rules.staffs[index];
        if !staff.gender_given {
            return Err(refuse_file(
                "",
                Show::Raw(staff.name.0, staff.name.1),
                " lacks gender",
            ));
        }
        if !staff.transport_given {
            return Err(refuse_file(
                "",
                Show::Raw(staff.name.0, staff.name.1),
                " lacks transport",
            ));
        }
        if staff.travel_at_most_name != (0, 0) {
            if rules.same(staff.travel_at_most_name, staff.name) {
                return Err(refuse_file(
                    "",
                    Show::Raw(staff.name.0, staff.name.1),
                    " has travel at most itself",
                ));
            }
            rules.staffs[index].travel_at_most = (0..rules.staff_count)
                .find(|&other| rules.same(rules.staffs[other].name, staff.travel_at_most_name))
                .map(|other| other as u16 + 1)
                .expect("the reference pass lets through only declared care workers");
        }
        if !staff.works_given {
            return Err(refuse_file(
                "",
                Show::Raw(staff.name.0, staff.name.1),
                " lacks works",
            ));
        }
        if staff.works_with.given && !rules.present[RULE_PAIRS] {
            return Err(refuse_file(
                "",
                Show::Raw(staff.name.0, staff.name.1),
                " has works with but the rules have no pairs",
            ));
        }
        if rules.present[RULE_PAIRS] && rules.pairing && staff.works_with.given {
            return Err(refuse_file(
                "pairing is given for everyone, and ",
                Show::Raw(staff.name.0, staff.name.1),
                " also has works with",
            ));
        }
        if rules.present[RULE_PAIRS] && !rules.pairing && !staff.works_with.given {
            return Err(refuse_file(
                "",
                Show::Raw(staff.name.0, staff.name.1),
                " lacks works with",
            ));
        }
        if staff.rest.is_some() && !rules.present[RULE_BREAK] {
            return Err(refuse_file(
                "",
                Show::Raw(staff.name.0, staff.name.1),
                " has a break but the rules have no break",
            ));
        }
    }
    for index in 0..rules.user_count {
        let user = rules.users[index];
        for line in rules.lines[usize::from(user.first_line)
            ..usize::from(user.first_line) + usize::from(user.line_count)]
            .iter()
        {
            if line.ideal.is_some() && !rules.present[RULE_IDEAL] {
                return Err(refuse_file(
                    "",
                    Show::Raw(user.name.0, user.name.1),
                    " has a call with an ideal start but the rules have no ideal start",
                ));
            }
            if line.early_carers != 0 && !rules.present[RULE_LEAVING] {
                return Err(refuse_file(
                    "",
                    Show::Raw(user.name.0, user.name.1),
                    " has a call that may be left early but the rules have no leaving early",
                ));
            }
        }
    }
    Ok(())
}
