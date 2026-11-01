screen "legal" {
    seed = "#6750A4"
    transition {
        enter = ["slide_in_from_end", "fade_in"]
        exit = "fade_out"
        pop_enter = "fade_in"
        pop_exit = ["slide_out_to_end", "fade_out"]
        millis = 600
    }
    state "content" {
        value = ["# 1. Who operates femi", "femi is operated by EARN $FEMI LTD, a private limited company registered in Scotland, company number SC604284, registered office 63 Dunnock House, Dunnock Road, Dunfermline, Scotland, KY11 8QE, trading as “femi market”. In this document, “we”, “us” and “femi” mean EARN $FEMI LTD. EARN $FEMI LTD is the data controller for the personal data described here.", "# 2. The service", "femi is software that helps you turn a song you supply into a music video using AI image and video generation. It is provided on an “as is” and “as available” basis through our apps and our website at studio.femi.market. Credits are purchased at earnfemi.com/pay or through the app store on your platform. We do not guarantee that any particular generation, model, output or feature will be available, uninterrupted, or fit for a specific purpose.", "# 3. Accounts", "You are responsible for activity under your account and for keeping your access secure. You must be old enough to enter into a contract in your jurisdiction to use femi.", "# 4. Credits and payment", "•  femi is paid for using credits — a prepaid balance you purchase up front; you choose how much.", "•  Credits are consumed when you generate content. The credit cost of each generation is shown to you before you confirm it.", "•  Payments are taken through the channel you bought from: Google Play Billing on Android, Apple In-App Purchase on iOS, or our web payment processor at earnfemi.com/pay. We receive a transaction reference and amount; we do not receive or store your full card number.", "•  Credits have no cash value, are not a deposit, and are non-refundable except as set out in our Refund & Cancellation Policy or where required by law.", "# 5. Your content", "You keep ownership of the song, lyrics, images and other material you upload. By uploading it you confirm you own it or hold the rights and permissions needed to use it with femi — including rights in the music, in any people shown in reference images, and in any third-party material. You must not upload content that is unlawful, infringing, or that uses another person’s likeness without permission.", "# 6. Generated output", "AI-generated output is produced by automated systems and may be imperfect or unexpected. You are responsible for reviewing output and for how you use, publish or distribute it. We make no warranty that output is original, non-infringing, or cleared for any particular commercial use, and you are responsible for any clearances your release requires.", "# 7. What personal data we collect", "•  Account information — the identifier you sign in with (such as an email address or a sign-in provider’s user ID) and a session token used to keep you signed in.", "•  Content you upload — the song audio, lyrics, reference images and any prompts or settings you supply to generate a music video.", "•  Generated output — the images, video and audio that femi produces from your inputs, along with the credit cost of each generation.", "•  Purchase and credit records — the date and amount of credit purchases and consumption, and a transaction reference issued by the relevant payment channel (Google Play, Apple, or the web payment processor). We do not receive or store full card numbers.", "•  Technical data — basic request metadata needed to operate the service, such as IP address, device type, app version, and error logs.", "femi does not request access to your contacts, precise location, microphone, or camera. Mobile apps request only the permissions their platform requires to process in-app purchases.", "# 8. How we use your data", "•  To provide the service — sign you in, run generations, deliver and store your output.", "•  To take payment and track your credit balance.", "•  To diagnose errors, prevent abuse, and improve reliability.", "•  To comply with legal obligations (tax, accounting, lawful requests).", "We do not sell your personal data. We do not use your uploaded content or generated output to train our own AI models.", "# 9. Legal basis (UK/EU GDPR)", "We process your data on the basis of (a) performance of a contract when you use femi or buy credits, (b) our legitimate interests in running and securing the service, and (c) legal obligation where applicable.", "# 10. Sharing & third-party providers", "To deliver generations, your inputs (song audio, images, prompts) are sent to third-party AI model and infrastructure providers. These providers process the content on our behalf to produce the requested output. Payment processing is handled by Google Play (Android), Apple (iOS), and our web payment processor. Service hosting and storage are provided by cloud infrastructure providers. We share only what each provider needs to perform its function. We do not sell your personal data to third parties.", "# 11. International transfers", "Some providers are located outside the UK/EEA. Where personal data is transferred internationally, we rely on appropriate safeguards such as the UK International Data Transfer Agreement or EU Standard Contractual Clauses.", "# 12. Retention", "We keep your account information and credit records for as long as your account exists and for a reasonable period afterwards to meet legal and accounting obligations. Uploaded content and generated output are retained while linked to your account; you can delete individual items at any time. Backups and logs are rotated on a rolling basis.", "# 13. Your rights", "Subject to applicable law, you have the right to access, correct, delete, restrict, or object to the processing of your personal data, and to data portability. To exercise any of these rights, use our contact form. You also have the right to complain to your local data protection authority — in the UK, the Information Commissioner’s Office (ico.org.uk).", "# 14. Account & data deletion", "You can request deletion of your femi account and associated personal data at any time by writing to us via the contact form. We will delete or anonymise your data within a reasonable period, except where we are required to retain certain records for legal, tax or fraud-prevention purposes.", "# 15. Children", "femi is not directed at children. You must be old enough to enter into a contract in your jurisdiction to use femi. We do not knowingly collect personal data from children. If you believe a child has provided us with personal data, contact us and we will delete it.", "# 16. Security", "We use industry-standard measures to protect your data in transit (HTTPS/TLS) and at rest. No system is perfectly secure; you are responsible for keeping your sign-in credentials confidential.", "# 17. Refunds and cancellations", "Credits are non-refundable once purchased, except where required by law or where set out in our Refund & Cancellation Policy, which forms part of these terms.", "# 18. Acceptable use", "You agree not to use femi to create content that is illegal, harmful, harassing, deceptive, or that infringes others’ rights, and not to attempt to disrupt or reverse-engineer the service.", "# 19. Limitation of liability", "To the fullest extent permitted by law, we are not liable for indirect or consequential loss, loss of profit, or loss of data arising from your use of femi. Nothing in this document excludes liability that cannot be excluded by law, including your non-excludable statutory consumer rights.", "# 20. Changes", "We may update this document or the service from time to time. Material changes will be shown on this page with an updated date.", "# 21. Governing law", "This document is governed by the law of Scotland, and the Scottish courts have jurisdiction, without affecting any mandatory consumer protections of your country of residence.", "# 22. Contact", "Questions about this document, your data, or anything else: use our contact form. EARN $FEMI LTD, 63 Dunnock House, Dunnock Road, Dunfermline, Scotland, KY11 8QE."]
    }

    box {
        fill_max_size = true
        background = "#09090D"
        content_align = "top_center"
        column {
            safe_content_padding = true
            fill_max_height = true
            scroll = "vertical"
            wrap_content_width = "center"
            width_in_max = 720
            fill_max_width = true
            padding_horizontal = 24
            padding_vertical = 22

            text {
                value = "Privacy, Terms & Legal"
                color = "#FFFFFF"
                font_size = 30
                line_height = 34
                font_weight = "bold"
            }
            spacer {
                height = 6
            }
            text {
                value = "Last updated 26 May 2026"
                color = "#FFFFFF@0.4"
                font_size = 12
            }
            spacer {
                height = 12
            }
            for {
                over = content
                as = "item"
                if {
                    when = starts_with(item, "# ")
                    spacer {
                        height = 16
                    }
                    text {
                        value = substr(item, 2, len(item))
                        color = "#FFFFFF"
                        font_size = 16
                        line_height = 22
                        font_weight = "semibold"
                    }
                    spacer {
                        height = 10
                    }
                    else {
                        text {
                            value = item
                            color = "#FFFFFF@0.72"
                            font_size = 14
                            line_height = 22
                        }
                        spacer {
                            height = 10
                        }
                    }
                }
            }
            spacer {
                height = 6
            }
            box {
                fill_max_width = true
                height = 1
                background = "#FFFFFF@0.1"
            }
            spacer {
                height = 14
            }
            text {
                value = "EARN $FEMI LTD — registered in Scotland, company no. SC604284.\nRegistered office: 63 Dunnock House, Dunnock Road, Dunfermline, KY11 8QE."
                color = "#FFFFFF@0.35"
                font_size = 11
                line_height = 16
            }
            spacer {
                height = 28
            }
        }
    }
}
