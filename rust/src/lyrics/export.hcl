screen "lyrics/export" {
    seed = "#7E57C2"
    arg "writing" {}
    # The rows the server keeps, as blob/*.rs lays them out: a writing holds its sections, lines, words (parts) and
    # phrases in slots, so each is read by its slot number.
    record "writing" {
        size = 256
        id = number(64, 8)
        point_of_view = number(80, 1)
        who = number(81, 1)
        when = number(82, 1)
        place = number(83, 1)
        want_direction = number(84, 1)
        want_effect = number(85, 1)
        audience = number(86, 1)
        insight = number(87, 1)
        response = number(88, 1)
        tone = number(89, 1)
        language = number(100, 4)
        sections = number(104, 2)
        lines = number(106, 2)
        parts = number(108, 2)
        phrases = number(110, 2)
        title = text(128, 36)
        message = text(192, 64)
    }
    record "section" {
        size = 8
        job = number(0, 1)
        stability = number(1, 1)
    }
    record "line" {
        size = 256
        section = number(0, 1)
        senses = number(1, 1)
        new_bit = number(2, 1)
        task_direction = number(3, 1)
        task_effect = number(4, 1)
        obstacle = number(5, 1)
        subtext = number(6, 1)
        who = number(7, 1)
        first_part = number(8, 2)
        parts = number(10, 2)
        language = number(12, 4)
        underline = text(24, 32)
        text = text(56, 200)
    }
    record "part" {
        size = 80
        language = number(0, 4)
        text = text(24, 56)
    }
    record "phrase" {
        size = 16
        first_part = number(0, 2)
        last_part = number(2, 2)
        language = number(4, 4)
        removed = number(8, 1)
    }
    record "language" {
        size = 256
        id = number(64, 8)
        tag = text(72, 16)
        english = text(128, 64)
        own = text(192, 64)
    }
    # This writing and what is inside it, in slot order; its languages; the text being built.
    state "writings" {
        value = []
    }
    state "sections" {
        value = []
    }
    state "lines" {
        value = []
    }
    state "parts" {
        value = []
    }
    state "phrases" {
        value = []
    }
    state "languages" {
        value = []
    }
    state "tags" {
        value = []
    }
    state "sense_names" {
        value = []
    }
    state "first_part" {
        value = 0
    }
    state "line_size" {
        value = 0
    }
    state "out" {
        value = ""
    }
    state "phrase_text" {
        value = ""
    }
    state "loaded" {
        value = false
    }
    state "jobs" {
        value = ["Intro", "Verse", "Pre-chorus", "Chorus", "Post-chorus", "Bridge", "Instrumental", "Outro"]
    }
    # One question at a time, in plain words; field is the row's field the answer is kept in.
    state "line_questions" {
        value = [
            { field = "task_direction", question = "What does the speaker want here?", answers = ["To pull them closer", "To push them away", "To keep things as they are"] },
            { field = "task_effect", question = "Is that meant to help them, use them or hurt them?", answers = ["Help them", "Use them", "Hurt them"] },
            { field = "subtext", question = "Does it mean more than it says?", answers = ["It means just what it says", "It means more", "It means less", "It means the opposite", "It means something else", "It's hiding something"] },
            { field = "obstacle", question = "What stands in the way?", answers = ["Nothing", "The speaker themself", "Another person", "Society", "Nature", "Fate"] },
            { field = "new_bit", question = "Does the speaker want something new from this line?", answers = ["No, same as before", "Yes, it turns here"] },
            { field = "who", question = "Who is this line said to?", answers = ["Themself", "A lover", "Family", "A friend", "An enemy", "A stranger", "A group", "A higher power", "A thing"] },
        ]
    }
    state "section_questions" {
        value = [
            { field = "job", question = "What part of the song is this?", answers = ["Intro", "Verse", "Pre-chorus", "Chorus", "Post-chorus", "Bridge", "Instrumental", "Outro"] },
            { field = "stability", question = "Should it feel settled or restless?", answers = ["Settled", "Restless"] },
        ]
    }
    state "writing_questions" {
        value = [
            { field = "point_of_view", question = "Who is speaking?", answers = ["I", "You", "He, she or they", "I, straight to you", "It changes"] },
            { field = "who", question = "Who is it said to?", answers = ["Themself", "A lover", "Family", "A friend", "An enemy", "A stranger", "A group", "A higher power", "A thing"] },
            { field = "want_direction", question = "Across the whole song, what does the speaker want?", answers = ["To pull them closer", "To push them away", "To keep things as they are"] },
            { field = "want_effect", question = "Is that meant to help, use or hurt?", answers = ["Help", "Use", "Hurt"] },
            { field = "tone", question = "How should it feel?", answers = ["Joy", "Trust", "Fear", "Surprise", "Sadness", "Disgust", "Anger", "Anticipation", "Calm"] },
            { field = "when", question = "When does it happen?", answers = ["In the past", "Now", "In the future", "Any time"] },
            { field = "place", question = "Where does it happen?", answers = ["At home", "Out in public", "In nature", "On the move", "Somewhere imagined", "Nowhere in particular"] },
            { field = "audience", question = "Who is it for?", answers = ["Just me", "One person", "People I know", "Everyone"] },
            { field = "insight", question = "What do they already know of this?", answers = ["They've lived it", "They fear it", "They want it", "They deny it", "They've never known it"] },
            { field = "response", question = "What should they do after hearing it?", answers = ["Think", "Feel", "Act"] },
        ]
    }

    state "senses" {
        value = [{ name = "Sight", bit = 1 }, { name = "Sound", bit = 2 }, { name = "Smell", bit = 4 }, { name = "Taste", bit = 8 }, { name = "Touch", bit = 16 }]
    }

    load {
        set {
            name = "loaded"
            value = false
        }
        call {
            name = "http.bytes"
            url = "${api_url()}/api/lyrics/writings/${writing}"
            as = "writing"
            into = "writings"
        }
        call {
            name = "http.bytes"
            url = "${api_url()}/api/lyrics/writings/${writing}/sections"
            as = "section"
            into = "sections"
        }
        call {
            name = "http.bytes"
            url = "${api_url()}/api/lyrics/writings/${writing}/lines"
            as = "line"
            into = "lines"
        }
        call {
            name = "http.bytes"
            url = "${api_url()}/api/lyrics/writings/${writing}/parts"
            as = "part"
            into = "parts"
        }
        call {
            name = "http.bytes"
            url = "${api_url()}/api/lyrics/writings/${writing}/phrases"
            as = "phrase"
            into = "phrases"
        }
        call {
            name = "http.bytes"
            url = "${api_url()}/api/lyrics/languages"
            writing = writing
            as = "language"
            into = "languages"
        }
        set {
            name = "loaded"
            value = true
        }
        set {
            name = "out"
            value = "writing \"${writing}\" {"
        }
        set {
            name = "out"
            value = "${out}\n  title = ${writings[0].title == "" ? "null" : "\"${replace(replace(replace(replace(writings[0].title, "\\", "\\\\"), "\"", "\\\""), "$${", "$$${"), "%%{", "%%%{")}\""}"
        }
        set {
            name = "out"
            value = "${out}\n  message = ${writings[0].message == "" ? "null" : "\"${replace(replace(replace(replace(writings[0].message, "\\", "\\\\"), "\"", "\\\""), "$${", "$$${"), "%%{", "%%%{")}\""}"
        }
        set {
            name = "out"
            value = "${out}\n  point_of_view = ${writings[0].point_of_view == 0 ? "null" : "\"${writing_questions[find(writing_questions, "field", "point_of_view")].answers[writings[0].point_of_view - 1]}\""}"
        }
        set {
            name = "out"
            value = "${out}\n  who = ${writings[0].who == 0 ? "null" : "\"${writing_questions[find(writing_questions, "field", "who")].answers[writings[0].who - 1]}\""}"
        }
        set {
            name = "out"
            value = "${out}\n  when = ${writings[0].when == 0 ? "null" : "\"${writing_questions[find(writing_questions, "field", "when")].answers[writings[0].when - 1]}\""}"
        }
        set {
            name = "out"
            value = "${out}\n  place = ${writings[0].place == 0 ? "null" : "\"${writing_questions[find(writing_questions, "field", "place")].answers[writings[0].place - 1]}\""}"
        }
        set {
            name = "out"
            value = "${out}\n  want_direction = ${writings[0].want_direction == 0 ? "null" : "\"${writing_questions[find(writing_questions, "field", "want_direction")].answers[writings[0].want_direction - 1]}\""}"
        }
        set {
            name = "out"
            value = "${out}\n  want_effect = ${writings[0].want_effect == 0 ? "null" : "\"${writing_questions[find(writing_questions, "field", "want_effect")].answers[writings[0].want_effect - 1]}\""}"
        }
        set {
            name = "out"
            value = "${out}\n  audience = ${writings[0].audience == 0 ? "null" : "\"${writing_questions[find(writing_questions, "field", "audience")].answers[writings[0].audience - 1]}\""}"
        }
        set {
            name = "out"
            value = "${out}\n  insight = ${writings[0].insight == 0 ? "null" : "\"${writing_questions[find(writing_questions, "field", "insight")].answers[writings[0].insight - 1]}\""}"
        }
        set {
            name = "out"
            value = "${out}\n  response = ${writings[0].response == 0 ? "null" : "\"${writing_questions[find(writing_questions, "field", "response")].answers[writings[0].response - 1]}\""}"
        }
        set {
            name = "out"
            value = "${out}\n  tone = ${writings[0].tone == 0 ? "null" : "\"${writing_questions[find(writing_questions, "field", "tone")].answers[writings[0].tone - 1]}\""}"
        }
        for {
            over = range(0, size(sections))
            as = "si"
            set {
                name = "out"
                value = "${out}\n\n  section \"${si + 1}\" {\n    sort = ${si + 1}"
            }
            set {
                name = "out"
                value = "${out}\n    job = ${sections[si].job == 0 ? "null" : "\"${section_questions[find(section_questions, "field", "job")].answers[sections[si].job - 1]}\""}"
            }
            set {
                name = "out"
                value = "${out}\n    stability = ${sections[si].stability == 0 ? "null" : "\"${section_questions[find(section_questions, "field", "stability")].answers[sections[si].stability - 1]}\""}"
            }
            for {
                over = range(0, size(lines))
                as = "li"
                if {
                    when = lines[li].section == si
                    set {
                        name = "first_part"
                        value = lines[li].first_part
                    }
                    set {
                        name = "line_size"
                        value = lines[li].parts
                    }
                    set {
                        name = "tags"
                        value = []
                    }
                    for {
                        over = range(0, line_size)
                        as = "k"
                        if {
                            when = index_of(tags, "\"${languages[find(languages, "id", parts[first_part + k].language)].tag}\"") == -1
                            set {
                                name = "tags"
                                value = append(tags, "\"${languages[find(languages, "id", parts[first_part + k].language)].tag}\"")
                            }
                        }
                    }
                    set {
                        name = "sense_names"
                        value = []
                    }
                    for {
                        over = senses
                        as = "sense"
                        if {
                            when = bit_and(lines[li].senses, sense.bit) != 0
                            set {
                                name = "sense_names"
                                value = append(sense_names, "\"${sense.name}\"")
                            }
                        }
                    }
                    set {
                        name = "out"
                        value = "${out}\n\n    line \"${li + 1}\" {\n      sort = ${li + 1}\n      text = \"${replace(replace(replace(replace(lines[li].text, "\\", "\\\\"), "\"", "\\\""), "$${", "$$${"), "%%{", "%%%{")}\"\n      languages = [${join(tags, ", ")}]\n      senses = [${join(sense_names, ", ")}]"
                    }
                    set {
                        name = "out"
                        value = "${out}\n      new_bit = ${lines[li].new_bit == 0 ? "null" : "\"${line_questions[find(line_questions, "field", "new_bit")].answers[lines[li].new_bit - 1]}\""}"
                    }
                    set {
                        name = "out"
                        value = "${out}\n      task_direction = ${lines[li].task_direction == 0 ? "null" : "\"${line_questions[find(line_questions, "field", "task_direction")].answers[lines[li].task_direction - 1]}\""}"
                    }
                    set {
                        name = "out"
                        value = "${out}\n      task_effect = ${lines[li].task_effect == 0 ? "null" : "\"${line_questions[find(line_questions, "field", "task_effect")].answers[lines[li].task_effect - 1]}\""}"
                    }
                    set {
                        name = "out"
                        value = "${out}\n      obstacle = ${lines[li].obstacle == 0 ? "null" : "\"${line_questions[find(line_questions, "field", "obstacle")].answers[lines[li].obstacle - 1]}\""}"
                    }
                    set {
                        name = "out"
                        value = "${out}\n      subtext = ${lines[li].subtext == 0 ? "null" : "\"${line_questions[find(line_questions, "field", "subtext")].answers[lines[li].subtext - 1]}\""}"
                    }
                    set {
                        name = "out"
                        value = "${out}\n      who = ${lines[li].who == 0 ? "null" : "\"${line_questions[find(line_questions, "field", "who")].answers[lines[li].who - 1]}\""}"
                    }
                    for {
                        over = range(0, size(phrases))
                        as = "pi"
                        if {
                            when = phrases[pi].removed == 0 && phrases[pi].first_part >= first_part && phrases[pi].first_part < first_part + line_size
                            set {
                                name = "phrase_text"
                                value = ""
                            }
                            for {
                                over = range(phrases[pi].first_part, min(phrases[pi].last_part, first_part + line_size - 1) + 1)
                                as = "k"
                                set {
                                    name = "phrase_text"
                                    value = phrase_text == "" ? parts[k].text : "${phrase_text} ${parts[k].text}"
                                }
                            }
                            set {
                                name = "out"
                                value = "${out}\n\n      phrase {\n        text = \"${replace(replace(replace(replace(phrase_text, "\\", "\\\\"), "\"", "\\\""), "$${", "$$${"), "%%{", "%%%{")}\"\n        language = \"${languages[find(languages, "id", phrases[pi].language)].tag}\"\n      }"
                            }
                        }
                    }
                    set {
                        name = "out"
                        value = "${out}\n    }"
                    }
                }
            }
            set {
                name = "out"
                value = "${out}\n  }"
            }
        }
        set {
            name = "out"
            value = "${out}\n}"
        }
    }

    scaffold {
        top_app_bar {
            title = "Export for an AI"
            subtitle = "Writing ${writing}"
            back = true
        }
        column {
            fill_max_size = true
            scroll = "vertical"
            padding = 16
            spaced_by = 12
            text {
                value = "Every annotation, named, ready to give to an external AI system or prompt."
                style = "body_medium"
            }
            surface {
                fill_max_width = true
                tone = "surface_container"
                shape = "medium"
                text {
                    value = out
                    monospace = true
                    style = "body_small"
                    padding = 12
                }
            }
        }
    }
}
