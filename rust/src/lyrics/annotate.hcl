screen "lyrics/annotate" {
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
    record "word" {
        size = 192
        id = number(64, 8)
        text = text(72, 56)
        language = number(128, 4)
    }
    record "language" {
        size = 256
        id = number(64, 8)
        tag = text(72, 16)
        english = text(128, 64)
        own = text(192, 64)
    }
    # This writing and what is inside it, in slot order; its languages and each line's, as tags; working values.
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
    state "song_languages" {
        value = []
    }
    state "tags" {
        value = []
    }
    state "chosen_language" {
        value = []
    }
    state "made_word" {
        value = []
    }
    state "picked" {
        value = ""
    }
    state "song_tags" {
        value = ""
    }
    state "line_tags" {
        value = {}
    }
    state "loaded" {
        value = false
    }
    state "languages" {
        value = ["en", "fr", "es", "pt", "de", "it", "yo", "sw"]
    }
    # Each choice of the whole writing: its field, its column in the sheet's writing row, and its names in value order.
    state "writing_fields" {
        value = [
            { name = "point_of_view", column = 2, label = "Point of view", names = ["First person", "Second person", "Third person", "Direct address", "Mixed"] },
            { name = "who", column = 3, label = "Spoken to", names = ["Self", "Lover", "Family", "Friend", "Enemy", "Stranger", "Group", "Higher power", "Thing"] },
            { name = "when", column = 4, label = "When", names = ["Past", "Present", "Future", "Timeless"] },
            { name = "place", column = 5, label = "Where", names = ["Home", "Public", "Nature", "Moving", "Imagined", "No place"] },
            { name = "want_direction", column = 6, label = "Super-objective: direction", names = ["Closer", "Apart", "Keep as is"] },
            { name = "want_effect", column = 7, label = "Super-objective: effect", names = ["Nurture", "Use", "Damage"] },
            { name = "audience", column = 8, label = "Audience", names = ["Self", "One person", "Circle", "Public"] },
            { name = "insight", column = 9, label = "Audience insight", names = ["Lived it", "Fears it", "Wants it", "Denies it", "Never knew it"] },
            { name = "response", column = 10, label = "Desired response", names = ["Think", "Feel", "Do"] },
            { name = "tone", column = 11, label = "Tone", names = ["Joy", "Trust", "Fear", "Surprise", "Sadness", "Disgust", "Anger", "Anticipation", "Calm"] },
        ]
    }
    # Each choice of a line: its field, its column in the sheet's line row, and its names in value order.
    state "line_fields" {
        value = [
            { name = "new_bit", column = 3, label = "New bit", names = ["No", "Yes"] },
            { name = "task_direction", column = 4, label = "Task: direction", names = ["Closer", "Apart", "Keep as is"] },
            { name = "task_effect", column = 5, label = "Task: effect", names = ["Nurture", "Use", "Damage"] },
            { name = "obstacle", column = 6, label = "Obstacle", names = ["None", "Self", "Person", "Society", "Nature", "Fate"] },
            { name = "subtext", column = 7, label = "Subtext", names = ["None", "More", "Less", "Opposite", "Other", "Hidden"] },
            { name = "who", column = 8, label = "Spoken to", names = ["Self", "Lover", "Family", "Friend", "Enemy", "Stranger", "Group", "Higher power", "Thing"] },
        ]
    }
    state "jobs" {
        value = ["Intro", "Verse", "Pre-chorus", "Refrain", "Post-chorus", "Bridge", "Instrumental", "Outro"]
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
            url = "${api_url()}/api/lyrics/languages"
            writing = writing
            as = "language"
            into = "song_languages"
        }
        set {
            name = "song_tags"
            value = ""
        }
        for {
            over = song_languages
            as = "language"
            set {
                name = "song_tags"
                value = song_tags == "" ? language.tag : "${song_tags} ${language.tag}"
            }
        }
        set {
            name = "line_tags"
            value = {}
        }
        for {
            over = range(0, size(lines))
            as = "li"
            set {
                name = "tags"
                value = []
            }
            for {
                over = range(0, lines[li].parts)
                as = "k"
                if {
                    when = index_of(tags, song_languages[find(song_languages, "id", parts[lines[li].first_part + k].language)].tag) == -1
                    set {
                        name = "tags"
                        value = append(tags, song_languages[find(song_languages, "id", parts[lines[li].first_part + k].language)].tag)
                    }
                }
            }
            set {
                name = "line_tags"
                value = put(line_tags, str(li), join(tags, " "))
            }
        }
        set {
            name = "loaded"
            value = true
        }
    }

    scaffold {
        top_app_bar {
            title = "Annotate"
            subtitle = "Writing ${writing}"
            back = true
        }
        column {
            fill_max_size = true
            scroll = "vertical"
            padding = 16
            spaced_by = 16

            if {
                when = loaded && size(writings) > 0
                text {
                    value = "The whole writing"
                    style = "title_large"
                }
                text {
                    value = "Languages: ${song_tags}"
                    style = "body_medium"
                }
                text {
                    value = "Title: ${writings[0].title == "" ? "not chosen, tap Make title on a line" : writings[0].title}"
                    style = "body_medium"
                }
                text {
                    value = "Single message: ${writings[0].message == "" ? "not chosen, tap Make message on a line" : writings[0].message}"
                    style = "body_medium"
                }
                for {
                    over = writing_fields
                    as = "field"
                    column {
                        spaced_by = 4
                        text {
                            value = field.label
                            style = "label_large"
                        }
                        flow_row {
                            spaced_by = 6
                            for {
                                over = range(0, size(field.names))
                                as = "i"
                                filter_chip {
                                    label = field.names[i]
                                    selected = get(writings[0], field.name) == i + 1
                                    on_click {
                                        call {
                                            name = "http.patch"
                                            url = "${api_url()}/api/lyrics/writings/${writing}/${field.name}"
                                            value = get(writings[0], field.name) == i + 1 ? 0 : i + 1
                                            into = "picked"
                                        }
                                        call {
                                            name = "http.bytes"
                                            url = "${api_url()}/api/lyrics/writings/${writing}"
                                            as = "writing"
                                            into = "writings"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                for {
                    over = range(0, size(sections))
                    as = "si"
                    surface {
                        fill_max_width = true
                        tone = si % 2 == 0 ? "primary_container" : "tertiary_container"
                        shape = "large"
                        column {
                            padding = 12
                            spaced_by = 6
                            text {
                                value = "Section ${si + 1}: ${sections[si].job == 0 ? "job not chosen" : jobs[sections[si].job - 1]}"
                                style = "title_medium"
                            }
                            flow_row {
                                spaced_by = 6
                                for {
                                    over = range(0, size(jobs))
                                    as = "i"
                                    filter_chip {
                                        label = jobs[i]
                                        selected = sections[si].job == i + 1
                                        on_click {
                                            call {
                                                name = "http.patch"
                                                url = "${api_url()}/api/lyrics/writings/${writing}/sections/${si}/job"
                                                value = sections[si].job == i + 1 ? 0 : i + 1
                                                into = "picked"
                                            }
                                            call {
                                                name = "http.bytes"
                                                url = "${api_url()}/api/lyrics/writings/${writing}/sections"
                                                as = "section"
                                                into = "sections"
                                            }
                                        }
                                    }
                                }
                            }
                            flow_row {
                                spaced_by = 6
                                for {
                                    over = range(0, 2)
                                    as = "i"
                                    filter_chip {
                                        label = ["Stable", "Unstable"][i]
                                        selected = sections[si].stability == i + 1
                                        on_click {
                                            call {
                                                name = "http.patch"
                                                url = "${api_url()}/api/lyrics/writings/${writing}/sections/${si}/stability"
                                                value = sections[si].stability == i + 1 ? 0 : i + 1
                                                into = "picked"
                                            }
                                            call {
                                                name = "http.bytes"
                                                url = "${api_url()}/api/lyrics/writings/${writing}/sections"
                                                as = "section"
                                                into = "sections"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    for {
                        over = range(0, size(lines))
                        as = "li"
                        if {
                            when = lines[li].section == si
                            outlined_card {
                                fill_max_width = true
                                column {
                                    padding = 12
                                    spaced_by = 6
                                    text {
                                        value = lines[li].text
                                        style = "title_medium"
                                    }
                                    text {
                                        value = "Languages: ${has(line_tags, str(li)) ? get(line_tags, str(li)) : ""}"
                                        style = "body_small"
                                    }
                                    flow_row {
                                        spaced_by = 6
                                        for {
                                            over = languages
                                            as = "i"
                                            filter_chip {
                                                label = i
                                                selected = song_languages[find(song_languages, "id", lines[li].language)].tag == i
                                                on_click {
                                                    call {
                                                        name = "http.bytes"
                                                        url = "${api_url()}/api/lyrics/languages"
                                                        search = i
                                                        as = "language"
                                                        into = "chosen_language"
                                                    }
                                                    for {
                                                        over = range(0, lines[li].parts)
                                                        as = "k"
                                                        call {
                                                            name = "http.post"
                                                            url = "${api_url()}/api/lyrics/words"
                                                            body = record("word", { text = parts[lines[li].first_part + k].text, language = chosen_language[find(chosen_language, "tag", i)].id })
                                                            as = "word"
                                                            into = "made_word"
                                                        }
                                                        call {
                                                            name = "http.patch"
                                                            url = "${api_url()}/api/lyrics/writings/${writing}/parts/${lines[li].first_part + k}/language"
                                                            value = chosen_language[find(chosen_language, "tag", i)].id
                                                            into = "picked"
                                                        }
                                                    }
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
                                                        url = "${api_url()}/api/lyrics/languages"
                                                        writing = writing
                                                        as = "language"
                                                        into = "song_languages"
                                                    }
                                                    set {
                                                        name = "song_tags"
                                                        value = ""
                                                    }
                                                    for {
                                                        over = song_languages
                                                        as = "language"
                                                        set {
                                                            name = "song_tags"
                                                            value = song_tags == "" ? language.tag : "${song_tags} ${language.tag}"
                                                        }
                                                    }
                                                    set {
                                                        name = "line_tags"
                                                        value = {}
                                                    }
                                                    for {
                                                        over = range(0, size(lines))
                                                        as = "li"
                                                        set {
                                                            name = "tags"
                                                            value = []
                                                        }
                                                        for {
                                                            over = range(0, lines[li].parts)
                                                            as = "k"
                                                            if {
                                                                when = index_of(tags, song_languages[find(song_languages, "id", parts[lines[li].first_part + k].language)].tag) == -1
                                                                set {
                                                                    name = "tags"
                                                                    value = append(tags, song_languages[find(song_languages, "id", parts[lines[li].first_part + k].language)].tag)
                                                                }
                                                            }
                                                        }
                                                        set {
                                                            name = "line_tags"
                                                            value = put(line_tags, str(li), join(tags, " "))
                                                        }
                                                    }
                                                    set {
                                                        name = "loaded"
                                                        value = true
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    text {
                                        value = "Senses"
                                        style = "label_large"
                                    }
                                    flow_row {
                                        spaced_by = 6
                                        for {
                                            over = senses
                                            as = "i"
                                            filter_chip {
                                                label = i.name
                                                selected = bit_and(lines[li].senses, i.bit) != 0
                                                on_click {
                                                    call {
                                                        name = "http.patch"
                                                        url = "${api_url()}/api/lyrics/writings/${writing}/lines/${li}/senses"
                                                        value = bit_xor(lines[li].senses, i.bit)
                                                        into = "picked"
                                                    }
                                                    call {
                                                        name = "http.bytes"
                                                        url = "${api_url()}/api/lyrics/writings/${writing}/lines"
                                                        as = "line"
                                                        into = "lines"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    for {
                                        over = line_fields
                                        as = "field"
                                        column {
                                            spaced_by = 4
                                            text {
                                                value = field.label
                                                style = "label_large"
                                            }
                                            flow_row {
                                                spaced_by = 6
                                                for {
                                                    over = range(0, size(field.names))
                                                    as = "i"
                                                    filter_chip {
                                                        label = field.names[i]
                                                        selected = get(lines[li], field.name) == i + 1
                                                        on_click {
                                                            call {
                                                                name = "http.patch"
                                                                url = "${api_url()}/api/lyrics/writings/${writing}/lines/${li}/${field.name}"
                                                                value = get(lines[li], field.name) == i + 1 ? 0 : i + 1
                                                                into = "picked"
                                                            }
                                                            call {
                                                                name = "http.bytes"
                                                                url = "${api_url()}/api/lyrics/writings/${writing}/lines"
                                                                as = "line"
                                                                into = "lines"
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    row {
                                        spaced_by = 8
                                        text_button {
                                            label = "Make title"
                                            on_click {
                                                call {
                                                    name = "http.patch"
                                                    url = "${api_url()}/api/lyrics/writings/${writing}/title"
                                                    value = lines[li].text
                                                    into = "picked"
                                                }
                                                call {
                                                    name = "http.bytes"
                                                    url = "${api_url()}/api/lyrics/writings/${writing}"
                                                    as = "writing"
                                                    into = "writings"
                                                }
                                            }
                                        }
                                        text_button {
                                            label = "Make message"
                                            on_click {
                                                call {
                                                    name = "http.patch"
                                                    url = "${api_url()}/api/lyrics/writings/${writing}/message"
                                                    value = lines[li].text
                                                    into = "picked"
                                                }
                                                call {
                                                    name = "http.bytes"
                                                    url = "${api_url()}/api/lyrics/writings/${writing}"
                                                    as = "writing"
                                                    into = "writings"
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
        }
    }
}
