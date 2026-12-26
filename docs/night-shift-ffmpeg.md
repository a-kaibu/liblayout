# Night Shift / FFmpeg

641 lines excluding blank lines and comments.

## [titles.ffgraph](media/ffmpeg/titles.ffgraph) (8 lines)

```text
color=black@0:s=510x250:r=30:d=3,format=rgba,
    drawtext=fontfile='C\:/Windows/Fonts/impact.ttf':fontsize=184:fontcolor=0xf8f8ed:x=0:y=44:text='NIGHT'[text0];
color=black@0:s=510x250:r=30:d=3,format=rgba,
    drawtext=fontfile='C\:/Windows/Fonts/impact.ttf':fontsize=184:fontcolor=0xd7ff44:x=0:y=44:text='SHIFT'[text1];
color=black@0:s=460x35:r=30:d=3,format=rgba,
    drawtext=fontfile='C\:/Windows/Fonts/consola.ttf':fontsize=20:fontcolor=0xffffff:x=0:y=4:text='E A R T H   /   F R O M   I S S'[text2];
[0:v][1:v][text0][text1][text2]
libplacebo_scene=w=1280:h=600:fps=30:/scene=titles.json[out]
```

## [titles.json](media/ffmpeg/titles.json) (141 lines)

```json
{
  "inputs": [
    {
      "fit": "cover",
      "dst_rect": {
        "x0": "0/1280",
        "x1": "1280/1280",
        "y0": "0/600",
        "y1": "600/600"
      }
    },
    {
      "fit": "cover",
      "dst_rect": {
        "x0": "0/1280",
        "x1": [
          {"pts":"0/1000","value":"1/1280","easing":"ease-in-out"},
          {"pts":"2340/1000","value":"1/1280","easing":"ease-in-out"},
          {"pts":"2700/1000","value":"20/1280","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"1280/1280"}
        ],
        "y0": "0/600",
        "y1": "600/600"
      },
      "z_index": 4,
      "params": {
        "transparency": [
          {"pts":"0/1000","value":1,"easing":"ease-in-out"},
          {"pts":"2340/1000","value":1,"easing":"ease-in-out"},
          {"pts":"2700/1000","value":0,"easing":"ease-in-out"},
          {"pts":"3000/1000","value":0}
        ]
      }
    },
    {
      "fit": "fill",
      "dst_rect": {
        "x0": [
          {"pts":"0/1000","value":"195/1280","easing":"ease-in-out"},
          {"pts":"2340/1000","value":"195/1280","easing":"ease-in-out"},
          {"pts":"2700/1000","value":"105/1280","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"15/1280"}
        ],
        "x1": [
          {"pts":"0/1000","value":"705/1280","easing":"ease-in-out"},
          {"pts":"2340/1000","value":"705/1280","easing":"ease-in-out"},
          {"pts":"2700/1000","value":"615/1280","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"525/1280"}
        ],
        "y0": [
          {"pts":"0/1000","value":"302/600","easing":"ease-in-out"},
          {"pts":"480/1000","value":"168/600","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"168/600"}
        ],
        "y1": [
          {"pts":"0/1000","value":"552/600","easing":"ease-in-out"},
          {"pts":"480/1000","value":"418/600","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"418/600"}
        ]
      },
      "z_index": 2,
      "params": {
        "transparency": [
          {"pts":"0/1000","value":1,"easing":"ease-in-out"},
          {"pts":"480/1000","value":0,"easing":"ease-in-out"},
          {"pts":"2700/1000","value":0,"easing":"ease-in-out"},
          {"pts":"3000/1000","value":1}
        ]
      }
    },
    {
      "fit": "fill",
      "dst_rect": {
        "x0": [
          {"pts":"0/1000","value":"666/1280","easing":"ease-in-out"},
          {"pts":"2340/1000","value":"666/1280","easing":"ease-in-out"},
          {"pts":"2700/1000","value":"721/1280","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"766/1280"}
        ],
        "x1": [
          {"pts":"0/1000","value":"1176/1280","easing":"ease-in-out"},
          {"pts":"2340/1000","value":"1176/1280","easing":"ease-in-out"},
          {"pts":"2700/1000","value":"1231/1280","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"1276/1280"}
        ],
        "y0": [
          {"pts":"0/1000","value":"28/600","easing":"ease-in-out"},
          {"pts":"480/1000","value":"138/600","easing":"ease-in-out"},
          {"pts":"810/1000","value":"168/600","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"168/600"}
        ],
        "y1": [
          {"pts":"0/1000","value":"278/600","easing":"ease-in-out"},
          {"pts":"480/1000","value":"388/600","easing":"ease-in-out"},
          {"pts":"810/1000","value":"418/600","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"418/600"}
        ]
      },
      "z_index": 2,
      "params": {
        "transparency": [
          {"pts":"0/1000","value":1,"easing":"ease-in-out"},
          {"pts":"480/1000","value":0.3,"easing":"ease-in-out"},
          {"pts":"810/1000","value":0,"easing":"ease-in-out"},
          {"pts":"2700/1000","value":0,"easing":"ease-in-out"},
          {"pts":"3000/1000","value":1}
        ]
      }
    },
    {
      "fit": "fill",
      "dst_rect": {
        "x0": "487/1280",
        "x1": "947/1280",
        "y0": [
          {"pts":"0/1000","value":"425/600","easing":"ease-in-out"},
          {"pts":"480/1000","value":"440/600","easing":"ease-in-out"},
          {"pts":"810/1000","value":"425/600","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"425/600"}
        ],
        "y1": [
          {"pts":"0/1000","value":"460/600","easing":"ease-in-out"},
          {"pts":"480/1000","value":"475/600","easing":"ease-in-out"},
          {"pts":"810/1000","value":"460/600","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"460/600"}
        ]
      },
      "z_index": 2,
      "params": {
        "transparency": [
          {"pts":"0/1000","value":1,"easing":"ease-in-out"},
          {"pts":"480/1000","value":1,"easing":"ease-in-out"},
          {"pts":"810/1000","value":0,"easing":"ease-in-out"},
          {"pts":"2340/1000","value":0,"easing":"ease-in-out"},
          {"pts":"2700/1000","value":1,"easing":"ease-in-out"},
          {"pts":"3000/1000","value":1}
        ]
      }
    }
  ]
}
```

## [cities.ffgraph](media/ffmpeg/cities.ffgraph) (10 lines)

```text
color=black@0:s=380x32:r=30:d=3,format=rgba,
    drawtext=fontfile='C\:/Windows/Fonts/consola.ttf':fontsize=20:fontcolor=0x0c1117:x=0:y=4:text='01   /   WEST COAST'[text0];
color=black@0:s=374x158:r=30:d=3,format=rgba,
    drawtext=fontfile='C\:/Windows/Fonts/impact.ttf':fontsize=116:fontcolor=0x0c1117:x=0:y=28:text='CITY'[text1];
color=black@0:s=374x158:r=30:d=3,format=rgba,
    drawtext=fontfile='C\:/Windows/Fonts/impact.ttf':fontsize=116:fontcolor=0x0c1117:x=0:y=28:text='LIGHTS'[text2];
color=black@0:s=380x32:r=30:d=3,format=rgba,
    drawtext=fontfile='C\:/Windows/Fonts/consola.ttf':fontsize=20:fontcolor=0x0c1117:x=0:y=5:text='19 AUG 2011      ISS 028'[text3];
[0:v][1:v][2:v][3:v][text0][text1][text2][text3]
libplacebo_scene=w=1280:h=600:fps=30:/scene=cities.json[out]
```

## [cities.json](media/ffmpeg/cities.json) (240 lines)

```json
{
  "inputs": [
    {
      "fit": "cover",
      "dst_rect": {
        "x0": "0/1280",
        "x1": [
          {"pts":"0/1000","value":"637/1280","easing":"ease-in-out"},
          {"pts":"720/1000","value":"637/1280","easing":"ease-in-out"},
          {"pts":"1650/1000","value":"764/1280","easing":"ease-in-out"},
          {"pts":"2010/1000","value":"764/1280","easing":"ease-in-out"},
          {"pts":"2400/1000","value":"425/1280","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"425/1280"}
        ],
        "y0": "0/600",
        "y1": "600/600"
      }
    },
    {
      "fit": "cover",
      "dst_rect": {
        "x0": [
          {"pts":"0/1000","value":"643/1280","easing":"ease-in-out"},
          {"pts":"720/1000","value":"643/1280","easing":"ease-in-out"},
          {"pts":"1650/1000","value":"770/1280","easing":"ease-in-out"},
          {"pts":"2010/1000","value":"770/1280","easing":"ease-in-out"},
          {"pts":"2400/1000","value":"431/1280","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"431/1280"}
        ],
        "x1": "1280/1280",
        "y0": "0/600",
        "y1": [
          {"pts":"0/1000","value":"446/600","easing":"ease-in-out"},
          {"pts":"420/1000","value":"396/600","easing":"ease-in-out"},
          {"pts":"720/1000","value":"297/600","easing":"ease-in-out"},
          {"pts":"1650/1000","value":"198/600","easing":"ease-in-out"},
          {"pts":"2010/1000","value":"198/600","easing":"ease-in-out"},
          {"pts":"2400/1000","value":"396/600","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"446/600"}
        ]
      }
    },
    {
      "fit": "cover",
      "dst_rect": {
        "x0": [
          {"pts":"0/1000","value":"643/1280","easing":"ease-in-out"},
          {"pts":"720/1000","value":"643/1280","easing":"ease-in-out"},
          {"pts":"1650/1000","value":"770/1280","easing":"ease-in-out"},
          {"pts":"2010/1000","value":"770/1280","easing":"ease-in-out"},
          {"pts":"2400/1000","value":"431/1280","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"431/1280"}
        ],
        "x1": "1280/1280",
        "y0": [
          {"pts":"0/1000","value":"452/600","easing":"ease-in-out"},
          {"pts":"420/1000","value":"402/600","easing":"ease-in-out"},
          {"pts":"720/1000","value":"303/600","easing":"ease-in-out"},
          {"pts":"1650/1000","value":"204/600","easing":"ease-in-out"},
          {"pts":"2010/1000","value":"204/600","easing":"ease-in-out"},
          {"pts":"2400/1000","value":"402/600","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"452/600"}
        ],
        "y1": "600/600"
      }
    },
    {
      "fit": "cover",
      "dst_rect": {
        "x0": "0/1280",
        "x1": [
          {"pts":"0/1000","value":"1280/1280","easing":"ease-in-out"},
          {"pts":"420/1000","value":"416/1280","easing":"ease-in-out"},
          {"pts":"2010/1000","value":"416/1280","easing":"ease-in-out"},
          {"pts":"2400/1000","value":"8/1280","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"8/1280"}
        ],
        "y0": "0/600",
        "y1": "600/600"
      },
      "z_index": 1
    },
    {
      "fit": "fill",
      "dst_rect": {
        "x0": [
          {"pts":"0/1000","value":"186/1280","easing":"ease-in-out"},
          {"pts":"420/1000","value":"36/1280","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"36/1280"}
        ],
        "x1": [
          {"pts":"0/1000","value":"566/1280","easing":"ease-in-out"},
          {"pts":"420/1000","value":"416/1280","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"416/1280"}
        ],
        "y0": [
          {"pts":"0/1000","value":"34/600","easing":"ease-in-out"},
          {"pts":"1650/1000","value":"34/600","easing":"ease-in-out"},
          {"pts":"2010/1000","value":"6/600","easing":"ease-in-out"},
          {"pts":"2400/1000","value":"34/600","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"34/600"}
        ],
        "y1": [
          {"pts":"0/1000","value":"66/600","easing":"ease-in-out"},
          {"pts":"1650/1000","value":"66/600","easing":"ease-in-out"},
          {"pts":"2010/1000","value":"38/600","easing":"ease-in-out"},
          {"pts":"2400/1000","value":"66/600","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"66/600"}
        ]
      },
      "z_index": 2,
      "params": {
        "transparency": [
          {"pts":"0/1000","value":1,"easing":"ease-in-out"},
          {"pts":"420/1000","value":0,"easing":"ease-in-out"},
          {"pts":"1650/1000","value":0,"easing":"ease-in-out"},
          {"pts":"2010/1000","value":1,"easing":"ease-in-out"},
          {"pts":"3000/1000","value":1}
        ]
      }
    },
    {
      "fit": "fill",
      "dst_rect": {
        "x0": [
          {"pts":"0/1000","value":"186/1280","easing":"ease-in-out"},
          {"pts":"420/1000","value":"36/1280","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"36/1280"}
        ],
        "x1": [
          {"pts":"0/1000","value":"560/1280","easing":"ease-in-out"},
          {"pts":"420/1000","value":"410/1280","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"410/1280"}
        ],
        "y0": [
          {"pts":"0/1000","value":"162/600","easing":"ease-in-out"},
          {"pts":"1650/1000","value":"162/600","easing":"ease-in-out"},
          {"pts":"2010/1000","value":"134/600","easing":"ease-in-out"},
          {"pts":"2400/1000","value":"162/600","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"162/600"}
        ],
        "y1": [
          {"pts":"0/1000","value":"320/600","easing":"ease-in-out"},
          {"pts":"1650/1000","value":"320/600","easing":"ease-in-out"},
          {"pts":"2010/1000","value":"292/600","easing":"ease-in-out"},
          {"pts":"2400/1000","value":"320/600","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"320/600"}
        ]
      },
      "z_index": 2,
      "params": {
        "transparency": [
          {"pts":"0/1000","value":1,"easing":"ease-in-out"},
          {"pts":"420/1000","value":0,"easing":"ease-in-out"},
          {"pts":"1650/1000","value":0,"easing":"ease-in-out"},
          {"pts":"2010/1000","value":1,"easing":"ease-in-out"},
          {"pts":"3000/1000","value":1}
        ]
      }
    },
    {
      "fit": "fill",
      "dst_rect": {
        "x0": [
          {"pts":"0/1000","value":"186/1280","easing":"ease-in-out"},
          {"pts":"420/1000","value":"36/1280","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"36/1280"}
        ],
        "x1": [
          {"pts":"0/1000","value":"560/1280","easing":"ease-in-out"},
          {"pts":"420/1000","value":"410/1280","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"410/1280"}
        ],
        "y0": [
          {"pts":"0/1000","value":"263/600","easing":"ease-in-out"},
          {"pts":"1650/1000","value":"263/600","easing":"ease-in-out"},
          {"pts":"2010/1000","value":"235/600","easing":"ease-in-out"},
          {"pts":"2400/1000","value":"263/600","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"263/600"}
        ],
        "y1": [
          {"pts":"0/1000","value":"421/600","easing":"ease-in-out"},
          {"pts":"1650/1000","value":"421/600","easing":"ease-in-out"},
          {"pts":"2010/1000","value":"393/600","easing":"ease-in-out"},
          {"pts":"2400/1000","value":"421/600","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"421/600"}
        ]
      },
      "z_index": 2,
      "params": {
        "transparency": [
          {"pts":"0/1000","value":1,"easing":"ease-in-out"},
          {"pts":"420/1000","value":0,"easing":"ease-in-out"},
          {"pts":"1650/1000","value":0,"easing":"ease-in-out"},
          {"pts":"2010/1000","value":1,"easing":"ease-in-out"},
          {"pts":"3000/1000","value":1}
        ]
      }
    },
    {
      "fit": "fill",
      "dst_rect": {
        "x0": [
          {"pts":"0/1000","value":"186/1280","easing":"ease-in-out"},
          {"pts":"420/1000","value":"36/1280","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"36/1280"}
        ],
        "x1": [
          {"pts":"0/1000","value":"566/1280","easing":"ease-in-out"},
          {"pts":"420/1000","value":"416/1280","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"416/1280"}
        ],
        "y0": [
          {"pts":"0/1000","value":"534/600","easing":"ease-in-out"},
          {"pts":"1650/1000","value":"534/600","easing":"ease-in-out"},
          {"pts":"2010/1000","value":"506/600","easing":"ease-in-out"},
          {"pts":"2400/1000","value":"534/600","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"534/600"}
        ],
        "y1": [
          {"pts":"0/1000","value":"566/600","easing":"ease-in-out"},
          {"pts":"1650/1000","value":"566/600","easing":"ease-in-out"},
          {"pts":"2010/1000","value":"538/600","easing":"ease-in-out"},
          {"pts":"2400/1000","value":"566/600","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"566/600"}
        ]
      },
      "z_index": 2,
      "params": {
        "transparency": [
          {"pts":"0/1000","value":1,"easing":"ease-in-out"},
          {"pts":"420/1000","value":0,"easing":"ease-in-out"},
          {"pts":"1650/1000","value":0,"easing":"ease-in-out"},
          {"pts":"2010/1000","value":1,"easing":"ease-in-out"},
          {"pts":"3000/1000","value":1}
        ]
      }
    }
  ]
}
```

## [pulse.ffgraph](media/ffmpeg/pulse.ffgraph) (2 lines)

```text

[0:v][1:v][2:v]
libplacebo_scene=w=1280:h=600:fps=30:/scene=pulse.json[out]
```

## [pulse.json](media/ffmpeg/pulse.json) (51 lines)

```json
{
  "inputs": [
    {
      "fit": "cover",
      "dst_rect": {
        "x0": "0/1280",
        "x1": [
          {"pts":"0/1000","value":"1057/1280","easing":"ease-out"},
          {"pts":"465/1000","value":"1057/1280","easing":"ease-out"},
          {"pts":"525/1000","value":"106/1280","easing":"ease-out"},
          {"pts":"1500/1000","value":"106/1280"}
        ],
        "y0": "0/600",
        "y1": "600/600"
      }
    },
    {
      "fit": "cover",
      "dst_rect": {
        "x0": [
          {"pts":"0/1000","value":"1063/1280","easing":"ease-out"},
          {"pts":"465/1000","value":"1063/1280","easing":"ease-out"},
          {"pts":"525/1000","value":"112/1280","easing":"ease-out"},
          {"pts":"1500/1000","value":"112/1280"}
        ],
        "x1": [
          {"pts":"0/1000","value":"1168/1280","easing":"ease-out"},
          {"pts":"960/1000","value":"1168/1280","easing":"ease-out"},
          {"pts":"1020/1000","value":"217/1280","easing":"ease-out"},
          {"pts":"1500/1000","value":"217/1280"}
        ],
        "y0": "0/600",
        "y1": "600/600"
      }
    },
    {
      "fit": "cover",
      "dst_rect": {
        "x0": [
          {"pts":"0/1000","value":"1174/1280","easing":"ease-out"},
          {"pts":"960/1000","value":"1174/1280","easing":"ease-out"},
          {"pts":"1020/1000","value":"223/1280","easing":"ease-out"},
          {"pts":"1500/1000","value":"223/1280"}
        ],
        "x1": "1280/1280",
        "y0": "0/600",
        "y1": "600/600"
      }
    }
  ]
}
```

## [aurora.ffgraph](media/ffmpeg/aurora.ffgraph) (6 lines)

```text
color=black@0:s=700x198:r=30:d=3,format=rgba,
    drawtext=fontfile='C\:/Windows/Fonts/impact.ttf':fontsize=146:fontcolor=0xffffff:x=0:y=35:text='AURORA'[text0];
color=black@0:s=650x40:r=30:d=3,format=rgba,
    drawtext=fontfile='C\:/Windows/Fonts/consola.ttf':fontsize=23:fontcolor=0xd7ff44:x=0:y=4:text='02   /   AUSTRALIS      17 SEP 2011'[text1];
[0:v][1:v][text0][text1]
libplacebo_scene=w=1280:h=600:fps=30:/scene=aurora.json[out]
```

## [aurora.json](media/ffmpeg/aurora.json) (108 lines)

```json
{
  "inputs": [
    {
      "fit": "cover",
      "dst_rect": {
        "x0": "0/1280",
        "x1": "1280/1280",
        "y0": "0/600",
        "y1": [
          {"pts":"0/1000","value":"296/600","easing":"ease-in-out"},
          {"pts":"600/1000","value":"197/600","easing":"ease-in-out"},
          {"pts":"1080/1000","value":"1/600","easing":"ease-in-out"},
          {"pts":"2490/1000","value":"1/600","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"148/600"}
        ]
      }
    },
    {
      "fit": "cover",
      "dst_rect": {
        "x0": "0/1280",
        "x1": "1280/1280",
        "y0": [
          {"pts":"0/1000","value":"304/600","easing":"ease-in-out"},
          {"pts":"600/1000","value":"205/600","easing":"ease-in-out"},
          {"pts":"1080/1000","value":"1/600","easing":"ease-in-out"},
          {"pts":"2490/1000","value":"1/600","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"156/600"}
        ],
        "y1": "600/600"
      }
    },
    {
      "fit": "fill",
      "dst_rect": {
        "x0": [
          {"pts":"0/1000","value":"52/1280","easing":"ease-in-out"},
          {"pts":"600/1000","value":"272/1280","easing":"ease-in-out"},
          {"pts":"1080/1000","value":"52/1280","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"52/1280"}
        ],
        "x1": [
          {"pts":"0/1000","value":"752/1280","easing":"ease-in-out"},
          {"pts":"600/1000","value":"972/1280","easing":"ease-in-out"},
          {"pts":"1080/1000","value":"752/1280","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"752/1280"}
        ],
        "y0": [
          {"pts":"0/1000","value":"338/600","easing":"ease-in-out"},
          {"pts":"2490/1000","value":"338/600","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"294/600"}
        ],
        "y1": [
          {"pts":"0/1000","value":"536/600","easing":"ease-in-out"},
          {"pts":"2490/1000","value":"536/600","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"492/600"}
        ]
      },
      "z_index": 1,
      "params": {
        "transparency": [
          {"pts":"0/1000","value":1,"easing":"ease-in-out"},
          {"pts":"600/1000","value":1,"easing":"ease-in-out"},
          {"pts":"1080/1000","value":0,"easing":"ease-in-out"},
          {"pts":"2490/1000","value":0,"easing":"ease-in-out"},
          {"pts":"3000/1000","value":1}
        ]
      }
    },
    {
      "fit": "fill",
      "dst_rect": {
        "x0": [
          {"pts":"0/1000","value":"52/1280","easing":"ease-in-out"},
          {"pts":"600/1000","value":"272/1280","easing":"ease-in-out"},
          {"pts":"1080/1000","value":"52/1280","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"52/1280"}
        ],
        "x1": [
          {"pts":"0/1000","value":"702/1280","easing":"ease-in-out"},
          {"pts":"600/1000","value":"922/1280","easing":"ease-in-out"},
          {"pts":"1080/1000","value":"702/1280","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"702/1280"}
        ],
        "y0": [
          {"pts":"0/1000","value":"510/600","easing":"ease-in-out"},
          {"pts":"2490/1000","value":"510/600","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"466/600"}
        ],
        "y1": [
          {"pts":"0/1000","value":"550/600","easing":"ease-in-out"},
          {"pts":"2490/1000","value":"550/600","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"506/600"}
        ]
      },
      "z_index": 1,
      "params": {
        "transparency": [
          {"pts":"0/1000","value":1,"easing":"ease-in-out"},
          {"pts":"600/1000","value":1,"easing":"ease-in-out"},
          {"pts":"1080/1000","value":0,"easing":"ease-in-out"},
          {"pts":"2490/1000","value":0,"easing":"ease-in-out"},
          {"pts":"3000/1000","value":1}
        ]
      }
    }
  ]
}
```

## [dawn.ffgraph](media/ffmpeg/dawn.ffgraph) (6 lines)

```text
color=black@0:s=920x245:r=30:d=3,format=rgba,
    drawtext=fontfile='C\:/Windows/Fonts/impact.ttf':fontsize=180:fontcolor=0xfffdf4:x=0:y=43:text='FIRST LIGHT'[text0];
color=black@0:s=660x38:r=30:d=3,format=rgba,
    drawtext=fontfile='C\:/Windows/Fonts/consola.ttf':fontsize=21:fontcolor=0xd7ff44:x=0:y=4:text='03   /   DAWN      FOOTAGE  NASA  ·  ISS'[text1];
[0:v][text0][text1]
libplacebo_scene=w=1280:h=600:fps=30:/scene=dawn.json[out]
```

## [dawn.json](media/ffmpeg/dawn.json) (69 lines)

```json
{
  "inputs": [
    {
      "fit": "cover",
      "dst_rect": {
        "x0": "0/1280",
        "x1": "1280/1280",
        "y0": "0/600",
        "y1": "600/600"
      }
    },
    {
      "fit": "fill",
      "dst_rect": {
        "x0": "213/1280",
        "x1": "1133/1280",
        "y0": [
          {"pts":"0/1000","value":"240/600","easing":"ease-in-out"},
          {"pts":"690/1000","value":"184/600","easing":"ease-in-out"},
          {"pts":"2280/1000","value":"184/600","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"156/600"}
        ],
        "y1": [
          {"pts":"0/1000","value":"485/600","easing":"ease-in-out"},
          {"pts":"690/1000","value":"429/600","easing":"ease-in-out"},
          {"pts":"2280/1000","value":"429/600","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"401/600"}
        ]
      },
      "z_index": 2,
      "params": {
        "transparency": [
          {"pts":"0/1000","value":1,"easing":"ease-in-out"},
          {"pts":"690/1000","value":0,"easing":"ease-in-out"},
          {"pts":"2280/1000","value":0,"easing":"ease-in-out"},
          {"pts":"3000/1000","value":1}
        ]
      }
    },
    {
      "fit": "fill",
      "dst_rect": {
        "x0": "411/1280",
        "x1": "1071/1280",
        "y0": [
          {"pts":"0/1000","value":"482/600","easing":"ease-in-out"},
          {"pts":"690/1000","value":"426/600","easing":"ease-in-out"},
          {"pts":"2280/1000","value":"426/600","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"398/600"}
        ],
        "y1": [
          {"pts":"0/1000","value":"520/600","easing":"ease-in-out"},
          {"pts":"690/1000","value":"464/600","easing":"ease-in-out"},
          {"pts":"2280/1000","value":"464/600","easing":"ease-in-out"},
          {"pts":"3000/1000","value":"436/600"}
        ]
      },
      "z_index": 2,
      "params": {
        "transparency": [
          {"pts":"0/1000","value":1,"easing":"ease-in-out"},
          {"pts":"690/1000","value":0,"easing":"ease-in-out"},
          {"pts":"2280/1000","value":0,"easing":"ease-in-out"},
          {"pts":"3000/1000","value":1}
        ]
      }
    }
  ]
}
```
