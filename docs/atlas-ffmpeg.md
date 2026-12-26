# Light Atlas / FFmpeg

631 lines excluding blank lines and comments.

## [atlas.ffgraph](media/ffmpeg/atlas.ffgraph) (14 lines)

```text
color=black@0:s=203x46:r=25:d=12,format=rgba,
    drawtext=fontfile='C\:/Windows/Fonts/segoeui.ttf':fontsize=32:fontcolor=0xfff5df:x=0:y=8:text='01   Ember'[text0];
color=black@0:s=203x46:r=25:d=12,format=rgba,
    drawtext=fontfile='C\:/Windows/Fonts/segoeui.ttf':fontsize=32:fontcolor=0xfff5df:x=0:y=8:text='04   Tide'[text1];
color=black@0:s=203x46:r=25:d=12,format=rgba,
    drawtext=fontfile='C\:/Windows/Fonts/segoeui.ttf':fontsize=32:fontcolor=0xfff5df:x=0:y=8:text='02   Alpine'[text2];
color=black@0:s=203x46:r=25:d=12,format=rgba,
    drawtext=fontfile='C\:/Windows/Fonts/segoeui.ttf':fontsize=32:fontcolor=0xfff5df:x=0:y=8:text='03   Orbit'[text3];
color=black@0:s=480x104:r=25:d=12,format=rgba,
    drawtext=fontfile='C\:/Windows/Fonts/georgia.ttf':fontsize=78:fontcolor=0xfff5de:x=0:y=18:text='Light Atlas'[text4];
color=black@0:s=340x28:r=25:d=12,format=rgba,
    drawtext=fontfile='C\:/Windows/Fonts/segoeui.ttf':fontsize=16:fontcolor=0xfff5de:x=0:y=4:text='F O U R   L A N D S C A P E S'[text5];
[0:v][1:v][2:v][3:v][4:v][text0][text1][text2][text3][text4][text5]
libplacebo_scene=w=960:h=540:fps=25:/scene=atlas.json[out]
```

## [atlas.json](media/ffmpeg/atlas.json) (617 lines)

```json
{
  "inputs": [
    {
      "fit": "cover",
      "dst_rect": {
        "x0": "10/960",
        "x1": [
          {"pts":"0/1000","value":"475/960","easing":"ease-in-out"},
          {"pts":"1440/1000","value":"475/960","easing":"ease-in-out"},
          {"pts":"2040/1000","value":"541/960","easing":"ease-in-out"},
          {"pts":"2520/1000","value":"674/960","easing":"ease-in-out"},
          {"pts":"3360/1000","value":"674/960","easing":"ease-in-out"},
          {"pts":"3840/1000","value":"475/960","easing":"ease-in-out"},
          {"pts":"4320/1000","value":"276/960","easing":"ease-in-out"},
          {"pts":"5160/1000","value":"276/960","easing":"ease-in-out"},
          {"pts":"5640/1000","value":"475/960","easing":"ease-in-out"},
          {"pts":"6600/1000","value":"475/960","easing":"ease-in-out"},
          {"pts":"7080/1000","value":"276/960","easing":"ease-in-out"},
          {"pts":"7920/1000","value":"276/960","easing":"ease-in-out"},
          {"pts":"8400/1000","value":"475/960","easing":"ease-in-out"},
          {"pts":"8880/1000","value":"674/960","easing":"ease-in-out"},
          {"pts":"9720/1000","value":"674/960","easing":"ease-in-out"},
          {"pts":"10200/1000","value":"382/960","easing":"ease-in-out"},
          {"pts":"10680/1000","value":"382/960","easing":"ease-in-out"},
          {"pts":"11280/1000","value":"475/960","easing":"ease-in-out"},
          {"pts":"12000/1000","value":"475/960"}
        ],
        "y0": "10/540",
        "y1": [
          {"pts":"0/1000","value":"265/540","easing":"ease-in-out"},
          {"pts":"1440/1000","value":"265/540","easing":"ease-in-out"},
          {"pts":"2040/1000","value":"350/540","easing":"ease-in-out"},
          {"pts":"2520/1000","value":"418/540","easing":"ease-in-out"},
          {"pts":"3360/1000","value":"418/540","easing":"ease-in-out"},
          {"pts":"3840/1000","value":"393/540","easing":"ease-in-out"},
          {"pts":"4320/1000","value":"265/540","easing":"ease-in-out"},
          {"pts":"7920/1000","value":"265/540","easing":"ease-in-out"},
          {"pts":"8400/1000","value":"138/540","easing":"ease-in-out"},
          {"pts":"8880/1000","value":"112/540","easing":"ease-in-out"},
          {"pts":"9720/1000","value":"112/540","easing":"ease-in-out"},
          {"pts":"10200/1000","value":"316/540","easing":"ease-in-out"},
          {"pts":"10680/1000","value":"316/540","easing":"ease-in-out"},
          {"pts":"11280/1000","value":"265/540","easing":"ease-in-out"},
          {"pts":"12000/1000","value":"265/540"}
        ]
      }
    },
    {
      "fit": "cover",
      "dst_rect": {
        "x0": "10/960",
        "x1": [
          {"pts":"0/1000","value":"475/960","easing":"ease-in-out"},
          {"pts":"1440/1000","value":"475/960","easing":"ease-in-out"},
          {"pts":"2040/1000","value":"541/960","easing":"ease-in-out"},
          {"pts":"2520/1000","value":"674/960","easing":"ease-in-out"},
          {"pts":"3360/1000","value":"674/960","easing":"ease-in-out"},
          {"pts":"3840/1000","value":"475/960","easing":"ease-in-out"},
          {"pts":"4320/1000","value":"276/960","easing":"ease-in-out"},
          {"pts":"5160/1000","value":"276/960","easing":"ease-in-out"},
          {"pts":"5640/1000","value":"475/960","easing":"ease-in-out"},
          {"pts":"6600/1000","value":"475/960","easing":"ease-in-out"},
          {"pts":"7080/1000","value":"276/960","easing":"ease-in-out"},
          {"pts":"7920/1000","value":"276/960","easing":"ease-in-out"},
          {"pts":"8400/1000","value":"475/960","easing":"ease-in-out"},
          {"pts":"8880/1000","value":"674/960","easing":"ease-in-out"},
          {"pts":"9720/1000","value":"674/960","easing":"ease-in-out"},
          {"pts":"10200/1000","value":"382/960","easing":"ease-in-out"},
          {"pts":"10680/1000","value":"382/960","easing":"ease-in-out"},
          {"pts":"11280/1000","value":"475/960","easing":"ease-in-out"},
          {"pts":"12000/1000","value":"475/960"}
        ],
        "y0": [
          {"pts":"0/1000","value":"275/540","easing":"ease-in-out"},
          {"pts":"1440/1000","value":"275/540","easing":"ease-in-out"},
          {"pts":"2040/1000","value":"360/540","easing":"ease-in-out"},
          {"pts":"2520/1000","value":"428/540","easing":"ease-in-out"},
          {"pts":"3360/1000","value":"428/540","easing":"ease-in-out"},
          {"pts":"3840/1000","value":"403/540","easing":"ease-in-out"},
          {"pts":"4320/1000","value":"275/540","easing":"ease-in-out"},
          {"pts":"7920/1000","value":"275/540","easing":"ease-in-out"},
          {"pts":"8400/1000","value":"148/540","easing":"ease-in-out"},
          {"pts":"8880/1000","value":"122/540","easing":"ease-in-out"},
          {"pts":"9720/1000","value":"122/540","easing":"ease-in-out"},
          {"pts":"10200/1000","value":"326/540","easing":"ease-in-out"},
          {"pts":"10680/1000","value":"326/540","easing":"ease-in-out"},
          {"pts":"11280/1000","value":"275/540","easing":"ease-in-out"},
          {"pts":"12000/1000","value":"275/540"}
        ],
        "y1": "530/540"
      }
    },
    {
      "fit": "cover",
      "dst_rect": {
        "x0": [
          {"pts":"0/1000","value":"485/960","easing":"ease-in-out"},
          {"pts":"1440/1000","value":"485/960","easing":"ease-in-out"},
          {"pts":"2040/1000","value":"551/960","easing":"ease-in-out"},
          {"pts":"2520/1000","value":"684/960","easing":"ease-in-out"},
          {"pts":"3360/1000","value":"684/960","easing":"ease-in-out"},
          {"pts":"3840/1000","value":"485/960","easing":"ease-in-out"},
          {"pts":"4320/1000","value":"286/960","easing":"ease-in-out"},
          {"pts":"5160/1000","value":"286/960","easing":"ease-in-out"},
          {"pts":"5640/1000","value":"485/960","easing":"ease-in-out"},
          {"pts":"6600/1000","value":"485/960","easing":"ease-in-out"},
          {"pts":"7080/1000","value":"286/960","easing":"ease-in-out"},
          {"pts":"7920/1000","value":"286/960","easing":"ease-in-out"},
          {"pts":"8400/1000","value":"485/960","easing":"ease-in-out"},
          {"pts":"8880/1000","value":"684/960","easing":"ease-in-out"},
          {"pts":"9720/1000","value":"684/960","easing":"ease-in-out"},
          {"pts":"10200/1000","value":"392/960","easing":"ease-in-out"},
          {"pts":"10680/1000","value":"392/960","easing":"ease-in-out"},
          {"pts":"11280/1000","value":"485/960","easing":"ease-in-out"},
          {"pts":"12000/1000","value":"485/960"}
        ],
        "x1": "950/960",
        "y0": "10/540",
        "y1": [
          {"pts":"0/1000","value":"265/540","easing":"ease-in-out"},
          {"pts":"1440/1000","value":"265/540","easing":"ease-in-out"},
          {"pts":"2040/1000","value":"180/540","easing":"ease-in-out"},
          {"pts":"2520/1000","value":"265/540","easing":"ease-in-out"},
          {"pts":"3360/1000","value":"265/540","easing":"ease-in-out"},
          {"pts":"3840/1000","value":"393/540","easing":"ease-in-out"},
          {"pts":"4320/1000","value":"418/540","easing":"ease-in-out"},
          {"pts":"5160/1000","value":"418/540","easing":"ease-in-out"},
          {"pts":"5640/1000","value":"265/540","easing":"ease-in-out"},
          {"pts":"6600/1000","value":"265/540","easing":"ease-in-out"},
          {"pts":"7080/1000","value":"112/540","easing":"ease-in-out"},
          {"pts":"7920/1000","value":"112/540","easing":"ease-in-out"},
          {"pts":"8400/1000","value":"138/540","easing":"ease-in-out"},
          {"pts":"8880/1000","value":"265/540","easing":"ease-in-out"},
          {"pts":"9720/1000","value":"265/540","easing":"ease-in-out"},
          {"pts":"10200/1000","value":"214/540","easing":"ease-in-out"},
          {"pts":"10680/1000","value":"214/540","easing":"ease-in-out"},
          {"pts":"11280/1000","value":"265/540","easing":"ease-in-out"},
          {"pts":"12000/1000","value":"265/540"}
        ]
      }
    },
    {
      "fit": "cover",
      "dst_rect": {
        "x0": [
          {"pts":"0/1000","value":"485/960","easing":"ease-in-out"},
          {"pts":"1440/1000","value":"485/960","easing":"ease-in-out"},
          {"pts":"2040/1000","value":"551/960","easing":"ease-in-out"},
          {"pts":"2520/1000","value":"684/960","easing":"ease-in-out"},
          {"pts":"3360/1000","value":"684/960","easing":"ease-in-out"},
          {"pts":"3840/1000","value":"485/960","easing":"ease-in-out"},
          {"pts":"4320/1000","value":"286/960","easing":"ease-in-out"},
          {"pts":"5160/1000","value":"286/960","easing":"ease-in-out"},
          {"pts":"5640/1000","value":"485/960","easing":"ease-in-out"},
          {"pts":"6600/1000","value":"485/960","easing":"ease-in-out"},
          {"pts":"7080/1000","value":"286/960","easing":"ease-in-out"},
          {"pts":"7920/1000","value":"286/960","easing":"ease-in-out"},
          {"pts":"8400/1000","value":"485/960","easing":"ease-in-out"},
          {"pts":"8880/1000","value":"684/960","easing":"ease-in-out"},
          {"pts":"9720/1000","value":"684/960","easing":"ease-in-out"},
          {"pts":"10200/1000","value":"392/960","easing":"ease-in-out"},
          {"pts":"10680/1000","value":"392/960","easing":"ease-in-out"},
          {"pts":"11280/1000","value":"485/960","easing":"ease-in-out"},
          {"pts":"12000/1000","value":"485/960"}
        ],
        "x1": "950/960",
        "y0": [
          {"pts":"0/1000","value":"275/540","easing":"ease-in-out"},
          {"pts":"1440/1000","value":"275/540","easing":"ease-in-out"},
          {"pts":"2040/1000","value":"190/540","easing":"ease-in-out"},
          {"pts":"2520/1000","value":"275/540","easing":"ease-in-out"},
          {"pts":"3360/1000","value":"275/540","easing":"ease-in-out"},
          {"pts":"3840/1000","value":"403/540","easing":"ease-in-out"},
          {"pts":"4320/1000","value":"428/540","easing":"ease-in-out"},
          {"pts":"5160/1000","value":"428/540","easing":"ease-in-out"},
          {"pts":"5640/1000","value":"275/540","easing":"ease-in-out"},
          {"pts":"6600/1000","value":"275/540","easing":"ease-in-out"},
          {"pts":"7080/1000","value":"122/540","easing":"ease-in-out"},
          {"pts":"7920/1000","value":"122/540","easing":"ease-in-out"},
          {"pts":"8400/1000","value":"148/540","easing":"ease-in-out"},
          {"pts":"8880/1000","value":"275/540","easing":"ease-in-out"},
          {"pts":"9720/1000","value":"275/540","easing":"ease-in-out"},
          {"pts":"10200/1000","value":"224/540","easing":"ease-in-out"},
          {"pts":"10680/1000","value":"224/540","easing":"ease-in-out"},
          {"pts":"11280/1000","value":"275/540","easing":"ease-in-out"},
          {"pts":"12000/1000","value":"275/540"}
        ],
        "y1": "530/540"
      }
    },
    {
      "fit": "cover",
      "dst_rect": {
        "x0": [
          {"pts":"0/1000","value":"0/960","easing":"ease-in-out"},
          {"pts":"1440/1000","value":"0/960","easing":"ease-in-out"},
          {"pts":"2040/1000","value":"596/960","easing":"ease-in-out"},
          {"pts":"2520/1000","value":"770/960","easing":"ease-in-out"},
          {"pts":"3360/1000","value":"770/960","easing":"ease-in-out"},
          {"pts":"3840/1000","value":"434/960","easing":"ease-in-out"},
          {"pts":"5160/1000","value":"434/960","easing":"ease-in-out"},
          {"pts":"5640/1000","value":"388/960","easing":"ease-in-out"},
          {"pts":"6120/1000","value":"355/960","easing":"ease-in-out"},
          {"pts":"6600/1000","value":"418/960","easing":"ease-in-out"},
          {"pts":"7080/1000","value":"418/960","easing":"ease-in-out"},
          {"pts":"7920/1000","value":"434/960","easing":"ease-in-out"},
          {"pts":"8880/1000","value":"434/960","easing":"ease-in-out"},
          {"pts":"9720/1000","value":"160/960","easing":"ease-in-out"},
          {"pts":"10200/1000","value":"88/960","easing":"ease-in-out"},
          {"pts":"10680/1000","value":"110/960","easing":"ease-in-out"},
          {"pts":"11280/1000","value":"0/960","easing":"ease-in-out"},
          {"pts":"12000/1000","value":"0/960"}
        ],
        "x1": [
          {"pts":"0/1000","value":"960/960","easing":"ease-in-out"},
          {"pts":"1440/1000","value":"960/960","easing":"ease-in-out"},
          {"pts":"2040/1000","value":"896/960","easing":"ease-in-out"},
          {"pts":"2520/1000","value":"842/960","easing":"ease-in-out"},
          {"pts":"3360/1000","value":"842/960","easing":"ease-in-out"},
          {"pts":"3840/1000","value":"526/960","easing":"ease-in-out"},
          {"pts":"5160/1000","value":"526/960","easing":"ease-in-out"},
          {"pts":"5640/1000","value":"572/960","easing":"ease-in-out"},
          {"pts":"6120/1000","value":"605/960","easing":"ease-in-out"},
          {"pts":"6600/1000","value":"542/960","easing":"ease-in-out"},
          {"pts":"7080/1000","value":"542/960","easing":"ease-in-out"},
          {"pts":"7920/1000","value":"526/960","easing":"ease-in-out"},
          {"pts":"8880/1000","value":"526/960","easing":"ease-in-out"},
          {"pts":"9720/1000","value":"224/960","easing":"ease-in-out"},
          {"pts":"10200/1000","value":"328/960","easing":"ease-in-out"},
          {"pts":"10680/1000","value":"502/960","easing":"ease-in-out"},
          {"pts":"11280/1000","value":"960/960","easing":"ease-in-out"},
          {"pts":"12000/1000","value":"960/960"}
        ],
        "y0": [
          {"pts":"0/1000","value":"0/540","easing":"ease-in-out"},
          {"pts":"1440/1000","value":"0/540","easing":"ease-in-out"},
          {"pts":"2040/1000","value":"54/540","easing":"ease-in-out"},
          {"pts":"2520/1000","value":"108/540","easing":"ease-in-out"},
          {"pts":"3360/1000","value":"108/540","easing":"ease-in-out"},
          {"pts":"3840/1000","value":"224/540","easing":"ease-in-out"},
          {"pts":"5160/1000","value":"224/540","easing":"ease-in-out"},
          {"pts":"5640/1000","value":"178/540","easing":"ease-in-out"},
          {"pts":"6120/1000","value":"145/540","easing":"ease-in-out"},
          {"pts":"6600/1000","value":"208/540","easing":"ease-in-out"},
          {"pts":"7080/1000","value":"208/540","easing":"ease-in-out"},
          {"pts":"7920/1000","value":"224/540","easing":"ease-in-out"},
          {"pts":"8880/1000","value":"224/540","easing":"ease-in-out"},
          {"pts":"9720/1000","value":"272/540","easing":"ease-in-out"},
          {"pts":"10200/1000","value":"150/540","easing":"ease-in-out"},
          {"pts":"10680/1000","value":"74/540","easing":"ease-in-out"},
          {"pts":"11280/1000","value":"0/540","easing":"ease-in-out"},
          {"pts":"12000/1000","value":"0/540"}
        ],
        "y1": [
          {"pts":"0/1000","value":"540/540","easing":"ease-in-out"},
          {"pts":"1440/1000","value":"540/540","easing":"ease-in-out"},
          {"pts":"2040/1000","value":"354/540","easing":"ease-in-out"},
          {"pts":"2520/1000","value":"180/540","easing":"ease-in-out"},
          {"pts":"3360/1000","value":"180/540","easing":"ease-in-out"},
          {"pts":"3840/1000","value":"316/540","easing":"ease-in-out"},
          {"pts":"5160/1000","value":"316/540","easing":"ease-in-out"},
          {"pts":"5640/1000","value":"362/540","easing":"ease-in-out"},
          {"pts":"6120/1000","value":"395/540","easing":"ease-in-out"},
          {"pts":"6600/1000","value":"332/540","easing":"ease-in-out"},
          {"pts":"7080/1000","value":"332/540","easing":"ease-in-out"},
          {"pts":"7920/1000","value":"316/540","easing":"ease-in-out"},
          {"pts":"8880/1000","value":"316/540","easing":"ease-in-out"},
          {"pts":"9720/1000","value":"336/540","easing":"ease-in-out"},
          {"pts":"10200/1000","value":"390/540","easing":"ease-in-out"},
          {"pts":"10680/1000","value":"466/540","easing":"ease-in-out"},
          {"pts":"11280/1000","value":"540/540","easing":"ease-in-out"},
          {"pts":"12000/1000","value":"540/540"}
        ]
      },
      "z_index": 2,
      "params": {
        "transparency": [
          {"pts":"0/1000","value":0,"easing":"ease-in-out"},
          {"pts":"2040/1000","value":0,"easing":"ease-in-out"},
          {"pts":"2520/1000","value":1,"easing":"ease-in-out"},
          {"pts":"5160/1000","value":1,"easing":"ease-in-out"},
          {"pts":"5640/1000","value":0,"easing":"ease-in-out"},
          {"pts":"6120/1000","value":0,"easing":"ease-in-out"},
          {"pts":"6600/1000","value":1,"easing":"ease-in-out"},
          {"pts":"9720/1000","value":1,"easing":"ease-in-out"},
          {"pts":"10200/1000","value":0,"easing":"ease-in-out"},
          {"pts":"12000/1000","value":0}
        ]
      }
    },
    {
      "fit": "fill",
      "dst_rect": {
        "x0": "34/960",
        "x1": "237/960",
        "y0": [
          {"pts":"0/1000","value":"217/540","easing":"ease-in-out"},
          {"pts":"1440/1000","value":"217/540","easing":"ease-in-out"},
          {"pts":"2040/1000","value":"302/540","easing":"ease-in-out"},
          {"pts":"2520/1000","value":"348/540","easing":"ease-in-out"},
          {"pts":"3360/1000","value":"348/540","easing":"ease-in-out"},
          {"pts":"3840/1000","value":"345/540","easing":"ease-in-out"},
          {"pts":"4320/1000","value":"217/540","easing":"ease-in-out"},
          {"pts":"7920/1000","value":"217/540","easing":"ease-in-out"},
          {"pts":"8400/1000","value":"90/540","easing":"ease-in-out"},
          {"pts":"8880/1000","value":"64/540","easing":"ease-in-out"},
          {"pts":"9720/1000","value":"64/540","easing":"ease-in-out"},
          {"pts":"10200/1000","value":"268/540","easing":"ease-in-out"},
          {"pts":"10680/1000","value":"268/540","easing":"ease-in-out"},
          {"pts":"11280/1000","value":"217/540","easing":"ease-in-out"},
          {"pts":"12000/1000","value":"217/540"}
        ],
        "y1": [
          {"pts":"0/1000","value":"263/540","easing":"ease-in-out"},
          {"pts":"1440/1000","value":"263/540","easing":"ease-in-out"},
          {"pts":"2040/1000","value":"348/540","easing":"ease-in-out"},
          {"pts":"2520/1000","value":"394/540","easing":"ease-in-out"},
          {"pts":"3360/1000","value":"394/540","easing":"ease-in-out"},
          {"pts":"3840/1000","value":"391/540","easing":"ease-in-out"},
          {"pts":"4320/1000","value":"263/540","easing":"ease-in-out"},
          {"pts":"7920/1000","value":"263/540","easing":"ease-in-out"},
          {"pts":"8400/1000","value":"136/540","easing":"ease-in-out"},
          {"pts":"8880/1000","value":"110/540","easing":"ease-in-out"},
          {"pts":"9720/1000","value":"110/540","easing":"ease-in-out"},
          {"pts":"10200/1000","value":"314/540","easing":"ease-in-out"},
          {"pts":"10680/1000","value":"314/540","easing":"ease-in-out"},
          {"pts":"11280/1000","value":"263/540","easing":"ease-in-out"},
          {"pts":"12000/1000","value":"263/540"}
        ]
      },
      "z_index": 1,
      "params": {
        "transparency": [
          {"pts":"0/1000","value":1,"easing":"ease-in-out"},
          {"pts":"2040/1000","value":1,"easing":"ease-in-out"},
          {"pts":"2520/1000","value":0,"easing":"ease-in-out"},
          {"pts":"3360/1000","value":0,"easing":"ease-in-out"},
          {"pts":"3840/1000","value":1,"easing":"ease-in-out"},
          {"pts":"12000/1000","value":1}
        ]
      }
    },
    {
      "fit": "fill",
      "dst_rect": {
        "x0": "34/960",
        "x1": "237/960",
        "y0": [
          {"pts":"0/1000","value":"482/540","easing":"ease-in-out"},
          {"pts":"8400/1000","value":"482/540","easing":"ease-in-out"},
          {"pts":"8880/1000","value":"460/540","easing":"ease-in-out"},
          {"pts":"9720/1000","value":"460/540","easing":"ease-in-out"},
          {"pts":"10200/1000","value":"482/540","easing":"ease-in-out"},
          {"pts":"12000/1000","value":"482/540"}
        ],
        "y1": [
          {"pts":"0/1000","value":"528/540","easing":"ease-in-out"},
          {"pts":"8400/1000","value":"528/540","easing":"ease-in-out"},
          {"pts":"8880/1000","value":"506/540","easing":"ease-in-out"},
          {"pts":"9720/1000","value":"506/540","easing":"ease-in-out"},
          {"pts":"10200/1000","value":"528/540","easing":"ease-in-out"},
          {"pts":"12000/1000","value":"528/540"}
        ]
      },
      "z_index": 1,
      "params": {
        "transparency": [
          {"pts":"0/1000","value":1,"easing":"ease-in-out"},
          {"pts":"8400/1000","value":1,"easing":"ease-in-out"},
          {"pts":"8880/1000","value":0,"easing":"ease-in-out"},
          {"pts":"9720/1000","value":0,"easing":"ease-in-out"},
          {"pts":"10200/1000","value":1,"easing":"ease-in-out"},
          {"pts":"12000/1000","value":1}
        ]
      }
    },
    {
      "fit": "fill",
      "dst_rect": {
        "x0": [
          {"pts":"0/1000","value":"509/960","easing":"ease-in-out"},
          {"pts":"1440/1000","value":"509/960","easing":"ease-in-out"},
          {"pts":"2040/1000","value":"575/960","easing":"ease-in-out"},
          {"pts":"2520/1000","value":"708/960","easing":"ease-in-out"},
          {"pts":"3360/1000","value":"708/960","easing":"ease-in-out"},
          {"pts":"3840/1000","value":"509/960","easing":"ease-in-out"},
          {"pts":"4320/1000","value":"310/960","easing":"ease-in-out"},
          {"pts":"5160/1000","value":"310/960","easing":"ease-in-out"},
          {"pts":"5640/1000","value":"509/960","easing":"ease-in-out"},
          {"pts":"6600/1000","value":"509/960","easing":"ease-in-out"},
          {"pts":"7080/1000","value":"310/960","easing":"ease-in-out"},
          {"pts":"7920/1000","value":"310/960","easing":"ease-in-out"},
          {"pts":"8400/1000","value":"509/960","easing":"ease-in-out"},
          {"pts":"8880/1000","value":"708/960","easing":"ease-in-out"},
          {"pts":"9720/1000","value":"708/960","easing":"ease-in-out"},
          {"pts":"10200/1000","value":"416/960","easing":"ease-in-out"},
          {"pts":"10680/1000","value":"416/960","easing":"ease-in-out"},
          {"pts":"11280/1000","value":"509/960","easing":"ease-in-out"},
          {"pts":"12000/1000","value":"509/960"}
        ],
        "x1": [
          {"pts":"0/1000","value":"712/960","easing":"ease-in-out"},
          {"pts":"1440/1000","value":"712/960","easing":"ease-in-out"},
          {"pts":"2040/1000","value":"778/960","easing":"ease-in-out"},
          {"pts":"2520/1000","value":"911/960","easing":"ease-in-out"},
          {"pts":"3360/1000","value":"911/960","easing":"ease-in-out"},
          {"pts":"3840/1000","value":"712/960","easing":"ease-in-out"},
          {"pts":"4320/1000","value":"513/960","easing":"ease-in-out"},
          {"pts":"5160/1000","value":"513/960","easing":"ease-in-out"},
          {"pts":"5640/1000","value":"712/960","easing":"ease-in-out"},
          {"pts":"6600/1000","value":"712/960","easing":"ease-in-out"},
          {"pts":"7080/1000","value":"513/960","easing":"ease-in-out"},
          {"pts":"7920/1000","value":"513/960","easing":"ease-in-out"},
          {"pts":"8400/1000","value":"712/960","easing":"ease-in-out"},
          {"pts":"8880/1000","value":"911/960","easing":"ease-in-out"},
          {"pts":"9720/1000","value":"911/960","easing":"ease-in-out"},
          {"pts":"10200/1000","value":"619/960","easing":"ease-in-out"},
          {"pts":"10680/1000","value":"619/960","easing":"ease-in-out"},
          {"pts":"11280/1000","value":"712/960","easing":"ease-in-out"},
          {"pts":"12000/1000","value":"712/960"}
        ],
        "y0": [
          {"pts":"0/1000","value":"217/540","easing":"ease-in-out"},
          {"pts":"1440/1000","value":"217/540","easing":"ease-in-out"},
          {"pts":"2040/1000","value":"132/540","easing":"ease-in-out"},
          {"pts":"2520/1000","value":"217/540","easing":"ease-in-out"},
          {"pts":"3360/1000","value":"217/540","easing":"ease-in-out"},
          {"pts":"3840/1000","value":"345/540","easing":"ease-in-out"},
          {"pts":"4320/1000","value":"348/540","easing":"ease-in-out"},
          {"pts":"5160/1000","value":"348/540","easing":"ease-in-out"},
          {"pts":"5640/1000","value":"217/540","easing":"ease-in-out"},
          {"pts":"6600/1000","value":"217/540","easing":"ease-in-out"},
          {"pts":"7080/1000","value":"64/540","easing":"ease-in-out"},
          {"pts":"7920/1000","value":"64/540","easing":"ease-in-out"},
          {"pts":"8400/1000","value":"90/540","easing":"ease-in-out"},
          {"pts":"8880/1000","value":"217/540","easing":"ease-in-out"},
          {"pts":"9720/1000","value":"217/540","easing":"ease-in-out"},
          {"pts":"10200/1000","value":"166/540","easing":"ease-in-out"},
          {"pts":"10680/1000","value":"166/540","easing":"ease-in-out"},
          {"pts":"11280/1000","value":"217/540","easing":"ease-in-out"},
          {"pts":"12000/1000","value":"217/540"}
        ],
        "y1": [
          {"pts":"0/1000","value":"263/540","easing":"ease-in-out"},
          {"pts":"1440/1000","value":"263/540","easing":"ease-in-out"},
          {"pts":"2040/1000","value":"178/540","easing":"ease-in-out"},
          {"pts":"2520/1000","value":"263/540","easing":"ease-in-out"},
          {"pts":"3360/1000","value":"263/540","easing":"ease-in-out"},
          {"pts":"3840/1000","value":"391/540","easing":"ease-in-out"},
          {"pts":"4320/1000","value":"394/540","easing":"ease-in-out"},
          {"pts":"5160/1000","value":"394/540","easing":"ease-in-out"},
          {"pts":"5640/1000","value":"263/540","easing":"ease-in-out"},
          {"pts":"6600/1000","value":"263/540","easing":"ease-in-out"},
          {"pts":"7080/1000","value":"110/540","easing":"ease-in-out"},
          {"pts":"7920/1000","value":"110/540","easing":"ease-in-out"},
          {"pts":"8400/1000","value":"136/540","easing":"ease-in-out"},
          {"pts":"8880/1000","value":"263/540","easing":"ease-in-out"},
          {"pts":"9720/1000","value":"263/540","easing":"ease-in-out"},
          {"pts":"10200/1000","value":"212/540","easing":"ease-in-out"},
          {"pts":"10680/1000","value":"212/540","easing":"ease-in-out"},
          {"pts":"11280/1000","value":"263/540","easing":"ease-in-out"},
          {"pts":"12000/1000","value":"263/540"}
        ]
      },
      "z_index": 1,
      "params": {
        "transparency": [
          {"pts":"0/1000","value":1,"easing":"ease-in-out"},
          {"pts":"3840/1000","value":1,"easing":"ease-in-out"},
          {"pts":"4320/1000","value":0,"easing":"ease-in-out"},
          {"pts":"5160/1000","value":0,"easing":"ease-in-out"},
          {"pts":"5640/1000","value":1,"easing":"ease-in-out"},
          {"pts":"12000/1000","value":1}
        ]
      }
    },
    {
      "fit": "fill",
      "dst_rect": {
        "x0": [
          {"pts":"0/1000","value":"509/960","easing":"ease-in-out"},
          {"pts":"1440/1000","value":"509/960","easing":"ease-in-out"},
          {"pts":"2040/1000","value":"575/960","easing":"ease-in-out"},
          {"pts":"2520/1000","value":"708/960","easing":"ease-in-out"},
          {"pts":"3360/1000","value":"708/960","easing":"ease-in-out"},
          {"pts":"3840/1000","value":"509/960","easing":"ease-in-out"},
          {"pts":"4320/1000","value":"310/960","easing":"ease-in-out"},
          {"pts":"5160/1000","value":"310/960","easing":"ease-in-out"},
          {"pts":"5640/1000","value":"509/960","easing":"ease-in-out"},
          {"pts":"6600/1000","value":"509/960","easing":"ease-in-out"},
          {"pts":"7080/1000","value":"310/960","easing":"ease-in-out"},
          {"pts":"7920/1000","value":"310/960","easing":"ease-in-out"},
          {"pts":"8400/1000","value":"509/960","easing":"ease-in-out"},
          {"pts":"8880/1000","value":"708/960","easing":"ease-in-out"},
          {"pts":"9720/1000","value":"708/960","easing":"ease-in-out"},
          {"pts":"10200/1000","value":"416/960","easing":"ease-in-out"},
          {"pts":"10680/1000","value":"416/960","easing":"ease-in-out"},
          {"pts":"11280/1000","value":"509/960","easing":"ease-in-out"},
          {"pts":"12000/1000","value":"509/960"}
        ],
        "x1": [
          {"pts":"0/1000","value":"712/960","easing":"ease-in-out"},
          {"pts":"1440/1000","value":"712/960","easing":"ease-in-out"},
          {"pts":"2040/1000","value":"778/960","easing":"ease-in-out"},
          {"pts":"2520/1000","value":"911/960","easing":"ease-in-out"},
          {"pts":"3360/1000","value":"911/960","easing":"ease-in-out"},
          {"pts":"3840/1000","value":"712/960","easing":"ease-in-out"},
          {"pts":"4320/1000","value":"513/960","easing":"ease-in-out"},
          {"pts":"5160/1000","value":"513/960","easing":"ease-in-out"},
          {"pts":"5640/1000","value":"712/960","easing":"ease-in-out"},
          {"pts":"6600/1000","value":"712/960","easing":"ease-in-out"},
          {"pts":"7080/1000","value":"513/960","easing":"ease-in-out"},
          {"pts":"7920/1000","value":"513/960","easing":"ease-in-out"},
          {"pts":"8400/1000","value":"712/960","easing":"ease-in-out"},
          {"pts":"8880/1000","value":"911/960","easing":"ease-in-out"},
          {"pts":"9720/1000","value":"911/960","easing":"ease-in-out"},
          {"pts":"10200/1000","value":"619/960","easing":"ease-in-out"},
          {"pts":"10680/1000","value":"619/960","easing":"ease-in-out"},
          {"pts":"11280/1000","value":"712/960","easing":"ease-in-out"},
          {"pts":"12000/1000","value":"712/960"}
        ],
        "y0": [
          {"pts":"0/1000","value":"482/540","easing":"ease-in-out"},
          {"pts":"6600/1000","value":"482/540","easing":"ease-in-out"},
          {"pts":"7080/1000","value":"460/540","easing":"ease-in-out"},
          {"pts":"7920/1000","value":"460/540","easing":"ease-in-out"},
          {"pts":"8400/1000","value":"482/540","easing":"ease-in-out"},
          {"pts":"12000/1000","value":"482/540"}
        ],
        "y1": [
          {"pts":"0/1000","value":"528/540","easing":"ease-in-out"},
          {"pts":"6600/1000","value":"528/540","easing":"ease-in-out"},
          {"pts":"7080/1000","value":"506/540","easing":"ease-in-out"},
          {"pts":"7920/1000","value":"506/540","easing":"ease-in-out"},
          {"pts":"8400/1000","value":"528/540","easing":"ease-in-out"},
          {"pts":"12000/1000","value":"528/540"}
        ]
      },
      "z_index": 1,
      "params": {
        "transparency": [
          {"pts":"0/1000","value":1,"easing":"ease-in-out"},
          {"pts":"6600/1000","value":1,"easing":"ease-in-out"},
          {"pts":"7080/1000","value":0,"easing":"ease-in-out"},
          {"pts":"7920/1000","value":0,"easing":"ease-in-out"},
          {"pts":"8400/1000","value":1,"easing":"ease-in-out"},
          {"pts":"12000/1000","value":1}
        ]
      }
    },
    {
      "fit": "fill",
      "dst_rect": {
        "x0": "282/960",
        "x1": "762/960",
        "y0": [
          {"pts":"0/1000","value":"199/540","easing":"ease-in-out"},
          {"pts":"960/1000","value":"199/540","easing":"ease-in-out"},
          {"pts":"1440/1000","value":"221/540","easing":"ease-in-out"},
          {"pts":"11280/1000","value":"221/540","easing":"ease-in-out"},
          {"pts":"11760/1000","value":"199/540","easing":"ease-in-out"},
          {"pts":"12000/1000","value":"199/540"}
        ],
        "y1": [
          {"pts":"0/1000","value":"303/540","easing":"ease-in-out"},
          {"pts":"960/1000","value":"303/540","easing":"ease-in-out"},
          {"pts":"1440/1000","value":"325/540","easing":"ease-in-out"},
          {"pts":"11280/1000","value":"325/540","easing":"ease-in-out"},
          {"pts":"11760/1000","value":"303/540","easing":"ease-in-out"},
          {"pts":"12000/1000","value":"303/540"}
        ]
      },
      "z_index": 3,
      "params": {
        "transparency": [
          {"pts":"0/1000","value":0,"easing":"ease-in-out"},
          {"pts":"960/1000","value":0,"easing":"ease-in-out"},
          {"pts":"1440/1000","value":1,"easing":"ease-in-out"},
          {"pts":"11280/1000","value":1,"easing":"ease-in-out"},
          {"pts":"11760/1000","value":0,"easing":"ease-in-out"},
          {"pts":"12000/1000","value":0}
        ]
      }
    },
    {
      "fit": "fill",
      "dst_rect": {
        "x0": "365/960",
        "x1": "705/960",
        "y0": [
          {"pts":"0/1000","value":"320/540","easing":"ease-in-out"},
          {"pts":"960/1000","value":"320/540","easing":"ease-in-out"},
          {"pts":"1440/1000","value":"342/540","easing":"ease-in-out"},
          {"pts":"11760/1000","value":"342/540","easing":"ease-in-out"},
          {"pts":"12000/1000","value":"320/540"}
        ],
        "y1": [
          {"pts":"0/1000","value":"348/540","easing":"ease-in-out"},
          {"pts":"960/1000","value":"348/540","easing":"ease-in-out"},
          {"pts":"1440/1000","value":"370/540","easing":"ease-in-out"},
          {"pts":"11760/1000","value":"370/540","easing":"ease-in-out"},
          {"pts":"12000/1000","value":"348/540"}
        ]
      },
      "z_index": 3,
      "params": {
        "transparency": [
          {"pts":"0/1000","value":0,"easing":"ease-in-out"},
          {"pts":"960/1000","value":0,"easing":"ease-in-out"},
          {"pts":"1440/1000","value":1,"easing":"ease-in-out"},
          {"pts":"11760/1000","value":1,"easing":"ease-in-out"},
          {"pts":"12000/1000","value":0}
        ]
      }
    }
  ]
}
```
