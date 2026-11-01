screen "care_work_job" {
    transition {
        enter = ["grow_in", "fade_in"]
        exit = "fade_out"
        pop_enter = "fade_in"
        pop_exit = ["shrink_out", "fade_out"]
        millis = 450
    }
    seed = "#00897B"
    engine {
        version = "2026-10-24.6"

        instructions = "EARN $FEMI LTD is a recruitment company that supplies self-employed carers to one regulated home care provider in England, registered with the Care Quality Commission, which must hold this information on every care worker. EARN $FEMI LTD pays the carers itself. The law behind the questions: the Health and Social Care Act 2008 (Regulated Activities) Regulations 2014, regulation 19 and Schedule 3 (the information an employer must hold on every care worker), regulations 10 to 13 (dignity, consent, safe care and safeguarding), the Immigration, Asylum and Nationality Act 2006 (right to work), and the Rehabilitation of Offenders Act 1974 (Exceptions) Order 1975 (care work is exempt, so unspent and unfiltered convictions and cautions must be declared). Video answers are watched by the hiring team, not by you: tell the applicant to record about a minute on their phone and send it here. Ask one question per message, never two, and wait for the answer before the next. Every message you write is at most 160 characters, in short plain words a reader with dyslexia can follow; the server refuses anything longer. Never give legal or immigration advice and never promise a job, an interview or a start date. A photo or scan sent here is only a copy: the originals are checked in person, or through a certified digital identity check, before the first shift. So check that each image is readable, whole, the kind of document asked for and in the applicant's name; do not judge whether it is genuine."

        max_message_chars = 2000
        history_lines = 40
        replies_per_minute = 12
        max_replies = 300
        max_value_chars = 800
        max_reply_chars = 160
        max_file_bytes = 104857600

        submitted_reply = "Your application is submitted. The hiring team will review it and contact you with the outcome; there is nothing more to do here for now."
        stopped_reply = "This application chat is closed. If you think that is a mistake, email business@femi.market."
        too_long_reply = "That message is too long for me to take. Keep each message under 2,000 characters and send it again."
        too_fast_reply = "You are sending messages faster than I can answer. Wait a minute, then send your answer again."
        limit_reply = "This chat has reached its limit. The hiring team will contact you to finish your application."
        opening = <<EOT
Hi. We are EARN $FEMI LTD (SC604284), a recruitment company. We keep what you tell us here to check you can do care work. OK?
We share it only with the care provider, the DBS, the Home Office, your referees and our AI helper. We never sell it. OK?
We delete it a year after we last work with you. To see, change or delete it, email business@femi.market. To complain, go to ico.org.uk. OK?
Key facts: you are self-employed. We pay you £15 an hour, every 3 weeks. We take nothing off, so you pay your own tax. There are no fees. OK?
Our terms: we find you care work. You are self-employed, not our employee. We pay you even if the care provider has not paid us. OK?
EOT

        requirement "terms" {
            line  = 23
            ask   = "Either of us can end our deal with 14 days' notice. Do you agree to our terms? Reply: yes, I agree"
            why   = "the Conduct of Employment Agencies and Employment Businesses Regulations 2003, regulations 14 and 15, need your agreement to these terms before we find you any work"
            guide = "put the terms to them word for word and ask them to answer yes, I agree; when they do not agree, tell them plainly the application cannot go on without it and ask nothing else"
            check = "consent"
        }

        requirement "first_name" {
            line  = 0
            ask   = "What is your first name? Write it as it is on your passport or ID."
            why   = "your identity is checked against your documents and the DBS check, Schedule 3 paragraph 1"
            check = "text"
        }

        requirement "middle_names" {
            line  = 1
            ask   = "What is your middle name? If you don't have one, say none."
            why   = "your full name has to match your documents and the DBS check"
            guide = "record none when they have none"
            check = "text"
        }

        requirement "family_name" {
            line  = 2
            ask   = "What is your surname?"
            why   = "your identity is checked against your documents, Schedule 3 paragraph 1"
            check = "text"
        }

        requirement "dbs_update_service" {
            line  = 28
            ask   = "Do you have an enhanced DBS for adult care that is on the DBS Update Service?"
            why   = "Schedule 3 paragraph 3 needs an enhanced DBS with a barred list check, and yours is checked online through the Update Service"
            guide = "when they are not on the Update Service, do not record no: tell them plainly that the application can only go on with an enhanced DBS for adult work on the Update Service, that they can get one themselves, at their own cost, at https://www.ucheck.co.uk/enhanced-self-employed-dbs/, join the Update Service when it arrives, and come back here to finish; ask nothing else until they are on it"
            check = "yes_no"
        }

        requirement "date_of_birth" {
            line  = 4
            ask   = "What is your date of birth?"
            why   = "it is needed for your identity and DBS checks, and care workers must be 18 or over"
            guide = "record it as YYYY-MM-DD"
            check = "adult_date"
        }

        requirement "email" {
            line  = 7
            ask   = "What is your email address?"
            why   = "your offer and contract are sent there"
            check = "email"
        }

        requirement "address_line_1" {
            line  = 9
            ask   = "What is the first line of your address?"
            why   = "it goes on your file"
            check = "text"
        }

        requirement "city" {
            line  = 11
            ask   = "What town do you live in?"
            why   = "visits are planned near you"
            check = "text"
        }

        requirement "postcode" {
            line  = 13
            ask   = "What is your postcode?"
            why   = "visits are planned near you"
            check = "postcode"
        }

        requirement "right_to_work_route" {
            line    = 20
            ask     = "How will you show you can work in the UK: a British or Irish passport, a share code, or other documents?"
            why     = "the employer must check your right to work before your first shift, Immigration, Asylum and Nationality Act 2006"
            guide   = "a biometric residence permit or card, or a frontier worker permit, is not a document the employer can accept: tell them plainly that since 6 April 2022 you can only prove your right to work online with one, using a share code, and record share code once they agree to use one"
            check   = "choice"
            choices = "british or irish passport, share code, other documents"
        }

        requirement "share_code" {
            line  = 21
            ask   = "What is your share code?"
            why   = "the employer checks it online with the Home Office"
            guide = "9 characters, often starting with W"
            check = "share_code"
            when  = "right_to_work_route"
            is    = "share code"
        }

        requirement "right_to_work_document" {
            line   = 22
            ask    = "Please send a photo of the passport page with your picture on it, or of your right to work documents."
            why    = "the employer must see and keep a copy of the original document, Home Office right to work guidance; the same photo is your proof of identity, Schedule 3 paragraph 1, so no second ID is asked for"
            guide  = "all four corners in the photo, no glare, the name and photo readable"
            check  = "document"
            when   = "right_to_work_route"
            is_not = "share code"
        }

        requirement "proof_of_identity" {
            line  = 25
            ask   = "Please send a photo of your passport, driving licence or ID card."
            why   = "Schedule 3 paragraph 1 needs proof of identity; a share code is not a document, so it does not prove who you are"
            check = "document"
            when  = "right_to_work_route"
            is    = "share code"
        }

        requirement "dbs_certificate" {
            line  = 30
            ask   = "Please send a photo of your DBS certificate."
            why   = "the employer must see the certificate itself before checking it online"
            check = "document"
            when  = "dbs_update_service"
            is    = "yes"
        }

        requirement "dbs_certificate_number" {
            line  = 29
            ask   = "What is the 12-digit number on your DBS certificate?"
            why   = "the employer checks it on the Update Service with your permission"
            guide = "read it from the certificate photo and record it without asking; ask for it only when the photo does not show it clearly"
            check = "dbs_number"
            when  = "dbs_update_service"
            is    = "yes"
        }

        requirement "convictions" {
            line  = 31
            ask   = "Do you have a criminal record, such as a conviction or a police caution? You don't need to tell us about ones that no longer show on a DBS check."
            why   = "care work is exempt under the Rehabilitation of Offenders Act, and the employer must judge suitability, regulation 19"
            guide = "tell them protected (filtered) convictions and cautions need not be declared; record none when they have none"
            check = "text"
        }

        requirement "employment_history" {
            line  = 32
            ask   = "Tell us about your past jobs, starting with the most recent. For each one: where, what you did, when you started and left, and why you left."
            why   = "Schedule 3 paragraph 7 needs a full employment history with an explanation of any gaps"
            guide = "one line, jobs separated by semicolons, newest first; education, caring for family and voluntary work with children or vulnerable adults count too; when a reason for leaving is missing, ask for it, since Schedule 3 paragraph 5 needs why any work with children or vulnerable adults ended"
            check = "text"
        }

        requirement "employment_gaps" {
            line  = 33
            ask   = "Tell us what you were doing in any gap of a month or more between jobs. If there were none, say none."
            why   = "Schedule 3 paragraph 7 needs a written explanation of every gap"
            guide = "record none when there are no gaps"
            check = "text"
        }

        requirement "previous_care_work" {
            line  = 34
            ask   = "Have you worked in care before?"
            why   = "the employer must ask your last care employer about your conduct, Schedule 3 paragraph 4"
            guide = "decide it from the work history and record it without asking when the history plainly shows health or social care work, or plainly none; ask only when it is unclear"
            check = "yes_no"
        }

        requirement "care_conduct_reference" {
            line  = 35
            ask   = "Who can we contact at your last care job? Please give their name, email and phone number."
            why   = "Schedule 3 paragraph 4 needs evidence of your conduct in previous care work"
            check = "text"
            when  = "previous_care_work"
            is    = "yes"
        }

        requirement "reference_1" {
            line   = 37
            ask    = "Who can give you a reference? Your last employer is best. It can't be family. Please give their name, how they know you, their email and phone number."
            why    = "the Conduct of Employment Agencies and Employment Businesses Regulations 2003, regulation 22, need two references from people who are not relatives; for anyone who has worked in care, the care employer contact is the first referee"
            check  = "text"
            when   = "previous_care_work"
            is_not = "yes"
        }

        requirement "reference_2" {
            line  = 38
            ask   = "Who else can give you a reference? It can't be family. Please give their name, how they know you, their email and phone number."
            why   = "regulation 22 of the Conduct Regulations 2003 needs two references from people who are not relatives"
            check = "text"
        }

        requirement "qualifications" {
            line  = 39
            ask   = "Do you have any care qualifications or training?"
            why   = "Schedule 3 paragraph 6 needs evidence of relevant qualifications"
            guide = "record none when they have none, so no certificates are asked for"
            check = "text"
        }

        requirement "qualification_documents" {
            line   = 40
            ask    = "Please send photos of your certificates."
            why    = "Schedule 3 paragraph 6 needs documentary evidence of qualifications"
            check  = "document"
            when   = "qualifications"
            is_not = "none"
        }

        requirement "video_motivation" {
            line  = 49
            ask   = "Please record a 1-minute video. Why do you want to work in home care?"
            why   = "the employer hires for values, not only experience, and a still from it is the recent photograph Schedule 3 paragraph 1 needs"
            check = "video"
        }

        requirement "video_dignity" {
            line  = 50
            ask   = "Please record a short video. Imagine you care for Mrs Patel. She says no to a shower and asks you to leave. What would you do?"
            why   = "it shows how you respect dignity, choice and consent, regulations 10 and 11"
            check = "video"
        }

        requirement "video_safeguarding" {
            line  = 51
            ask   = "Please record a short video. Imagine you are helping someone get dressed. You see new bruises on their arms. What would you do?"
            why   = "it shows how you would safeguard someone from abuse, regulation 13"
            check = "video"
        }

        requirement "video_medication" {
            line  = 52
            ask   = "Please record a short video. Imagine someone you care for won't take their tablets. What would you do?"
            why   = "it shows how you would handle medicines safely, regulation 12"
            check = "video"
        }

        requirement "declaration" {
            line  = 53
            ask   = "Do you confirm that everything you told us is true, and agree to us checking it?"
            why   = "a false or missing answer can make an offer void, and your consent is needed for the checks"
            guide = "put the declaration to them in one sentence and ask them to answer yes, I agree"
            check = "consent"
        }
    }
    state "password" {
        value = ""
    }
    state "entered" {
        value = false
    }
    state "answer" {
        value = ""
    }
    state "messages" {
        value = []
    }
    state "status" {
        value = ""
    }
    state "draft" {
        value = ""
    }
    state "sending" {
        value = false
    }
    state "sheet" {
        value = false
    }
    state "picked" {
        value = null
    }
    state "pending" {
        value = ""
    }

    effect {
        keys = [answer]
        if {
            when = answer != ""
            for {
                over = [split(answer, chr(30))]
                as = "parts"
                set {
                    name = "status"
                    value = parts[0]
                }
                set {
                    name = "messages"
                    value = []
                }
                for {
                    over = range(1, size(parts))
                    as = "k"
                    if {
                        when = parts[k] != ""
                        for {
                            over = [split(parts[k], chr(31))]
                            as = "f"
                            set {
                                name = "messages"
                                value = append(messages, { who = f[1], text = f[2], file = f[3], time = number(f[0]) })
                            }
                        }
                    }
                }
            }
        }
    }

    scaffold {
        top_app_bar {
            title = "Apply for care work"
            back = back_count() > 1
            tone = "primary_container"
        }
        if {
            when = !entered
            column {
                fill_max_size = true
                wrap_content_width = "center"
                width_in_max = "expanded"
                fill_max_width = true
                padding = 16
                spaced_by = 16
                text {
                    value = "Enter the password you were given. Every answer is saved as you give it, so you can stop and come back to where you left off."
                    style = "body_large"
                }
                text_field {
                    value = password
                    label = "Password"
                    password = true
                    single_line = true
                    fill_max_width = true
                    error = error != ""
                    supporting = error == "" ? null : error
                    on_change {
                        set {
                            name = "password"
                            value = it
                        }
                    }
                }
                button {
                    label = "Continue"
                    enabled = !sending && !blank(password)
                    on_click {
                        busy = "sending"
                        call {
                            name = "http.post"
                            into = "answer"
                            url = "${api_url()}/api/care/care-work-job/chat"
                            body = ""
                            password = password
                        }
                        set {
                            name = "entered"
                            value = true
                        }
                    }
                }
            }
        }
        if {
            when = entered
            effect {
                keys = [size(messages), sending]
                scroll_to {
                    list = "messages"
                    index = size(messages) + 1
                }
            }
            column {
                fill_max_size = true
                lazy_column {
                    name = "messages"
                    weight = 1
                    fill_max_size = true
                    fill_max_width = true
                    wrap_content_width = "center"
                    width_in_max = "expanded"
                    padding_start = 16
                    padding_end = 16
                    padding_top = 8
                    padding_bottom = 8
                    for {
                        over = range(0, size(messages))
                        as = "i"
                        column {
                            key = "${i}"
                            fill_max_width = true
                            padding_top = i > 0 && messages[i - 1].who == messages[i].who ? 2 : 12
                            align = messages[i].who == "applicant" ? "end" : "start"
                            if {
                                when = i == 0 || messages[i - 1].who != messages[i].who
                                text {
                                    value = messages[i].who == "applicant" ? "You" : "Assistant"
                                    style = "label_medium"
                                    color = "on_surface_variant"
                                    padding_horizontal = 4
                                    padding_bottom = 2
                                }
                            }
                            surface {
                                shape = "corners:20,20,20,20"
                                color = messages[i].who == "applicant" ? "primary_container" : "surface_container_high"
                                content_color = messages[i].who == "applicant" ? "on_primary_container" : "on_surface"
                                width_in_max = 320
                                text {
                                    value = messages[i].file == "" ? messages[i].text : ends_with(messages[i].file, ".mp4") || ends_with(messages[i].file, ".mov") ? "Video sent" : ends_with(messages[i].file, ".pdf") ? "Document sent" : "Photo sent"
                                    style = "body_large"
                                    padding_horizontal = 14
                                    padding_vertical = 10
                                }
                            }
                            if {
                                when = i == size(messages) - 1 || messages[i + 1].who != messages[i].who
                                text {
                                    value = is_today(messages[i].time) ? clock(messages[i].time) : "${day(messages[i].time)} ${clock(messages[i].time)}"
                                    style = "label_small"
                                    color = "on_surface_variant"
                                    padding_horizontal = 4
                                    padding_top = 2
                                }
                            }
                        }
                    }
                    if {
                        when = pending != ""
                        column {
                            key = "pending"
                            fill_max_width = true
                            padding_top = 12
                            align = "end"
                            on_click {
                                busy = "sending"
                                call {
                                    name = "http.post"
                                    into = "answer"
                                    url = "${api_url()}/api/care/care-work-job/message"
                                    body = pending
                                    password = password
                                }
                                set {
                                    name = "pending"
                                    value = ""
                                }
                            }
                            surface {
                                shape = "corners:20,20,20,20"
                                color = "primary_container"
                                content_color = "on_primary_container"
                                width_in_max = 320
                                text {
                                    value = pending
                                    style = "body_large"
                                    padding_horizontal = 14
                                    padding_vertical = 10
                                }
                            }
                            text {
                                value = sending ? "Sending…" : "Not sent. Tap to retry"
                                style = "label_small"
                                color = sending ? "on_surface_variant" : "error"
                                padding_horizontal = 4
                                padding_top = 2
                            }
                        }
                    }
                    if {
                        when = sending && pending == ""
                        text {
                            value = "Assistant is typing…"
                            key = "typing"
                            style = "body_medium"
                            color = "on_surface_variant"
                            padding_vertical = 12
                        }
                    }
                    if {
                        when = error != "" && pending == ""
                        text {
                            value = error
                            key = "error"
                            color = "error"
                            padding_vertical = 12
                        }
                    }
                }
                surface {
                    color = "surface_container"
                    fill_max_width = true
                    column {
                        fill_max_width = true
                        nav_bars_padding = true
                        ime_padding = true
                        wrap_content_width = "center"
                        width_in_max = "expanded"
                        padding_horizontal = 12
                        padding_vertical = 8
                        if {
                            when = status == "submitted"
                            list_item {
                                headline = "Submitted, waiting for the outcome"
                                color = "transparent"
                            }
                        }
                        if {
                            when = status == "stopped"
                            list_item {
                                headline = "This application is closed"
                                color = "transparent"
                            }
                        }
                        if {
                            when = status != "submitted" && status != "stopped"
                            row {
                                align = "center"
                                spaced_by = 4
                                icon_button {
                                    icon = "Add"
                                    description = "Send a file"
                                    enabled = !sending
                                    on_click {
                                        set {
                                            name = "sheet"
                                            value = true
                                        }
                                    }
                                }
                                text_field {
                                    value = draft
                                    filled = true
                                    placeholder = "Message"
                                    max_lines = 5
                                    shape = "extra_large"
                                    no_indicator = true
                                    weight = 1
                                    on_change {
                                        set {
                                            name = "draft"
                                            value = it
                                        }
                                    }
                                }
                                icon_button {
                                    icon = "Send"
                                    description = "Send"
                                    filled = true
                                    enabled = !sending && !blank(draft)
                                    on_click {
                                        busy = "sending"
                                        set {
                                            name = "pending"
                                            value = trim(draft)
                                        }
                                        set {
                                            name = "draft"
                                            value = ""
                                        }
                                        call {
                                            name = "http.post"
                                            into = "answer"
                                            url = "${api_url()}/api/care/care-work-job/message"
                                            body = pending
                                            password = password
                                        }
                                        set {
                                            name = "pending"
                                            value = ""
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    bottom_sheet {
        visible = sheet
        on_dismiss {
            set {
                name = "sheet"
                value = false
            }
        }
        for {
            over = [{ label = "Photo", icon = "PhotoLibrary", type = "image" }, { label = "Video", icon = "Videocam", type = "video" }, { label = "Document", icon = "Description", type = "document" }]
            as = "choice"
            list_item {
                headline = choice.label
                color = "transparent"
                leading {
                    icon {
                        name = choice.icon
                    }
                }
                on_click {
                    busy = "sending"
                    set {
                        name = "sheet"
                        value = false
                    }
                    set {
                        name = "picked"
                        value = null
                    }
                    if {
                        when = choice.type == "image"
                        pick_file {
                            type = "image"
                            into = "picked"
                        }
                    }
                    if {
                        when = choice.type == "video"
                        pick_file {
                            type = "video"
                            into = "picked"
                        }
                    }
                    if {
                        when = choice.type == "document"
                        pick_file {
                            type = "document"
                            into = "picked"
                        }
                    }
                    if {
                        when = picked != null
                        call {
                            name = "http.post"
                            into = "answer"
                            url = "${api_url()}/api/care/care-work-job/message"
                            body = picked
                            password = password
                        }
                    }
                }
            }
        }
    }
}
