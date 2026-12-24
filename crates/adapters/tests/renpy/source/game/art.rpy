image bg harbour = "scenes/pier at dusk.png"
image bg old harbour = "bg harbour"
image bg night = Solid("#102030")
image an smile = Transform("sprites/an.png", zoom=0.5)
image sea:
    "scenes/sea 1.png" with dissolve
    pause 0.5
    "scenes/sea 2.png"
    repeat
image clock = Text("12:00")
image bg any = "scenes/[place].png"
