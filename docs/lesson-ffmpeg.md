# Split Screen / FFmpeg

133 lines excluding blank lines and comments.

## [lesson.ffgraph](media/ffmpeg/lesson.ffgraph) (12 lines)

```text
color=black@0:s=368x32:r=25:d=6,format=rgba,
    drawtext=fontfile='C\:/Windows/Fonts/consola.ttf':fontsize=22:fontcolor=0x8bebcf:x=0:y=3:text='01  /  CSS GRID'[text0];
color=black@0:s=368x98:r=25:d=6,format=rgba,
    drawtext=fontfile='C\:/Windows/Fonts/impact.ttf':fontsize=68:fontcolor=0xffffff:x=0:y=17:text='Split screen'[text1];
color=black@0:s=368x32:r=25:d=6,format=rgba,
    drawtext=fontfile='C\:/Windows/Fonts/consola.ttf':fontsize=22:fontcolor=0xbbbec7:x=0:y=3:text='grid-template-columns\:'[text2];
color=black@0:s=368x48:r=25:d=6,format=rgba,
    drawtext=fontfile='C\:/Windows/Fonts/consola.ttf':fontsize=33:fontcolor=0xfffbdc:x=0:y=7:text='2fr 1fr;'[text3];
color=black@0:s=368x48:r=25:d=6,format=rgba,
    drawtext=fontfile='C\:/Windows/Fonts/consola.ttf':fontsize=33:fontcolor=0xfffbdc:x=0:y=7:text='1fr 1fr;'[text4];
[0:v][1:v][text0][text1][text2][text3][text4]
libplacebo_scene=w=960:h=540:fps=25:/scene=lesson.json[out]
```

## [lesson.json](media/ffmpeg/lesson.json) (121 lines)

```json
{
  "inputs": [
    {
      "fit": "cover",
      "dst_rect": {
        "x0": "418/960",
        "x1": [
          {"pts":"0/1000","value":"761/960","easing":"ease-in-out"},
          {"pts":"1500/1000","value":"761/960","easing":"ease-in-out"},
          {"pts":"2700/1000","value":"675/960","easing":"ease-in-out"},
          {"pts":"4800/1000","value":"675/960","easing":"ease-in-out"},
          {"pts":"6000/1000","value":"761/960"}
        ],
        "y0": "28/540",
        "y1": "512/540"
      }
    },
    {
      "fit": "cover",
      "dst_rect": {
        "x0": [
          {"pts":"0/1000","value":"761/960","easing":"ease-in-out"},
          {"pts":"1500/1000","value":"761/960","easing":"ease-in-out"},
          {"pts":"2700/1000","value":"675/960","easing":"ease-in-out"},
          {"pts":"4800/1000","value":"675/960","easing":"ease-in-out"},
          {"pts":"6000/1000","value":"761/960"}
        ],
        "x1": "932/960",
        "y0": "28/540",
        "y1": "512/540"
      }
    },
    {
      "fit": "fill",
      "dst_rect": {
        "x0": "28/960",
        "x1": "396/960",
        "y0": "113/540",
        "y1": "145/540"
      }
    },
    {
      "fit": "fill",
      "dst_rect": {
        "x0": "28/960",
        "x1": "396/960",
        "y0": "159/540",
        "y1": "257/540"
      }
    },
    {
      "fit": "fill",
      "dst_rect": {
        "x0": "28/960",
        "x1": "396/960",
        "y0": "271/540",
        "y1": "303/540"
      }
    },
    {
      "fit": "fill",
      "dst_rect": {
        "x0": [
          {"pts":"0/1000","value":"44/960","easing":"ease-in-out"},
          {"pts":"1500/1000","value":"44/960","easing":"ease-in-out"},
          {"pts":"2700/1000","value":"28/960","easing":"ease-in-out"},
          {"pts":"4800/1000","value":"28/960","easing":"ease-in-out"},
          {"pts":"6000/1000","value":"44/960"}
        ],
        "x1": [
          {"pts":"0/1000","value":"412/960","easing":"ease-in-out"},
          {"pts":"1500/1000","value":"412/960","easing":"ease-in-out"},
          {"pts":"2700/1000","value":"396/960","easing":"ease-in-out"},
          {"pts":"4800/1000","value":"396/960","easing":"ease-in-out"},
          {"pts":"6000/1000","value":"412/960"}
        ],
        "y0": "317/540",
        "y1": "365/540"
      },
      "params": {
        "transparency": [
          {"pts":"0/1000","value":0,"easing":"ease-in-out"},
          {"pts":"1500/1000","value":0,"easing":"ease-in-out"},
          {"pts":"2700/1000","value":0.68,"easing":"ease-in-out"},
          {"pts":"4800/1000","value":0.68,"easing":"ease-in-out"},
          {"pts":"6000/1000","value":0}
        ]
      }
    },
    {
      "fit": "fill",
      "dst_rect": {
        "x0": [
          {"pts":"0/1000","value":"28/960","easing":"ease-in-out"},
          {"pts":"1500/1000","value":"28/960","easing":"ease-in-out"},
          {"pts":"2700/1000","value":"44/960","easing":"ease-in-out"},
          {"pts":"4800/1000","value":"44/960","easing":"ease-in-out"},
          {"pts":"6000/1000","value":"28/960"}
        ],
        "x1": [
          {"pts":"0/1000","value":"396/960","easing":"ease-in-out"},
          {"pts":"1500/1000","value":"396/960","easing":"ease-in-out"},
          {"pts":"2700/1000","value":"412/960","easing":"ease-in-out"},
          {"pts":"4800/1000","value":"412/960","easing":"ease-in-out"},
          {"pts":"6000/1000","value":"396/960"}
        ],
        "y0": "379/540",
        "y1": "427/540"
      },
      "params": {
        "transparency": [
          {"pts":"0/1000","value":0.68,"easing":"ease-in-out"},
          {"pts":"1500/1000","value":0.68,"easing":"ease-in-out"},
          {"pts":"2700/1000","value":0,"easing":"ease-in-out"},
          {"pts":"4800/1000","value":0,"easing":"ease-in-out"},
          {"pts":"6000/1000","value":0.68}
        ]
      }
    }
  ]
}
```
