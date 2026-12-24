define m = Character("Mai", image="mai")
define an = Character("An", image="an")
default outfit = "coat"
default rain = False

init python:
    step = 0.25

transform spot(x=0.5, z=1.0):
    yanchor 1.0 subpixel True
    on show:
        ypos 1.03 zoom z*0.9 alpha 0.0
        xcenter x yoffset -20
        easein .25 yoffset 0 zoom z*1.0 alpha 1.0
    on replace:
        parallel:
            easein .25 xcenter x zoom z*1.0
        parallel:
            easein .15 yoffset 0 ypos 1.03
    on hide:
        linear .5 xpos 4.0

transform near:
    spot(step, z=1.2)

layeredimage mai:
    image_format "sprites/mai/{image}.png"
    yoffset 10

    always "mai_back"

    if outfit == "coat":
        "mai_coat"
    elif outfit == "dress":
        "mai_dress"

    if rain:
        "mai_umbrella" xpos 20

    group face auto:
        attribute calm default
        attribute smile:
            "mai_smile" pos (0, 0)

    group eyes variant "one":
        attribute open default
        attribute wink if_any ["calm", "smile"]

    group hands multiple:
        attribute wave null
        attribute map "mai_map" xoffset 40 yoffset 60

    attribute bow default if_not ["hat"]:
        "mai_bow"

    attribute hat at Transform(xpos=150, zoom=0.5):
        "mai_hat"

image bo = Composite((520, 860),
    (0, 0), "sprites/bo_body.png",
    (0, 0), im.Flip("sprites/bo_arm.png", horizontal=True),
    (170, 110), "sprites/bo_face.png")
image bo far = Transform("bo", zoom=0.5)

label meeting:
    scene bg harbour
    show mai at left
    show bo at spot(0.8), Transform(xoffset=50) zorder 2
    m smile "You came."
    show an smile behind bo:
        xalign 0.4 yalign 1.0
        linear 1.0 xalign 0.5
    m -bow hat @ wink "Take the map."
    show mai map at near
    hide bo
    jump map
