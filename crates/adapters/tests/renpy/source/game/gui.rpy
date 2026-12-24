init offset = -2

init python:
    gui.init(1920, 1080)

define gui.text_size = 33
define gui.textbox_height = 278
define gui.dialogue_xpos = 402
define gui.dialogue_width = 1116

init python:
    if renpy.variant("small"):
        gui.textbox_height = 360
