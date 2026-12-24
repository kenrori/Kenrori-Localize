define an = Character(_("An"))
default place = _("the harbour")

label start:
    scene bg harbour
    show an smile
    "Rain falls on [place]."
    an "Did you  bring the \"map\"?\nWe need it."
    "Old sailor" "A storm is coming."
    menu:
        "What do you say?"
        "Show the map." if place:
            jump map
        "Say nothing.":
            an "Then we wait."
    return

label map:
    voice "an_01.ogg"
    an "{b}Good.{/b} 100%% sure?"
    $ renpy.notify(_("Map found"))
    return

screen board(title=_("Notice board")):
    text "Today"
    textbutton "Leave" action Return()
    label _("Prices")
    text "[place]"
    if place:
        textbutton _("Ask") action Notify(_("Nobody answers."))
