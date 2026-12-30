# Kubo

## The stages

| Sign | Means        |
|------|--------------|
| `@`  | start        |
| `o`  | cube         |
| `L`  | lamp         |
| `C`  | cracked cube |
| `S`  | switch       |
| `J`  | spring       |
| `b`  | balloon      |

### First light

- given stage = 1
- then kinds of danger = 0

```
      @
     o o
    o o o
 b o o o o b
  o o o o o
 o o o o o o
```

### Lamplight

- given stage = 2
- then die due in ~ 6
- then another die after ~ 7
- then kinds of danger = 1

```
       @
      o o
     o L o
    o o o o
 b o L o L o b
  o o o o o o
 o o L o L o o
```

### Thin ice

- given stage = 3
- then die due in ~ 8
- then another die after ~ 8
- then moth due in ~ 14
- then another moth after ~ 12
- then kinds of danger = 2

```
    @
   o o
b o C o
 o C C o
o o C o o
 o C C o
  o C o b
   o o
    o
```

### Night shift

- given stage = 4
- then moth due in ~ 10
- then another moth after ~ 12
- then shadow due in ~ 7
- then another shadow after ~ 6
- then kinds of danger = 2

```
     o @ o
    o o o o
   o S o o o
b o o o o o o b
 o o o o S o o
```

### Springtime

- given stage = 5
- then die due in ~ 7
- then another die after ~ 8
- then glitch due in ~ 12
- then another glitch after ~ 6
- then kinds of danger = 2

```
      @
     o o
    J o J
 b o o o o b
  o   J   o
 o o o o o o
  o o o o o
```

### Starlight

- given stage = 6
- then bonus stage = yes
- then kinds of danger = 0

```
   o o @ o o
    o L L o
   b o o o b
    o L L o
   o o o o o
```

### Mixtape

- given stage = 7
- then die due in ~ 6
- then another die after ~ 6
- then moth due in ~ 16
- then another moth after ~ 12
- then shadow due in ~ 10
- then another shadow after ~ 6
- then kinds of danger = 3

```
       @
      o o
     L o L
  b o C o C b
   o o S o o
  o L o o L o
 o o C o C o o
```

### Hourglass

- given stage = 8
- then die due in ~ 6
- then another die after ~ 6
- then moth due in ~ 15
- then another moth after ~ 11
- then glitch due in ~ 9
- then another glitch after ~ 5
- then kinds of danger = 3

```
 o o @ o o
  o L o L
   o C o
  b J o b
   o o o
  o L S o
 o o o o o
```

### Checkers

- given stage = 9
- then die due in ~ 8
- then another die after ~ 6
- then shadow due in ~ 6
- then another shadow after ~ 5
- then glitch due in ~ 12
- then another glitch after ~ 5
- then kinds of danger = 3

```
      @
     L o
    o J o
 b L o o L b
  o o C o o
   o L o L
    o J o
     o o
      o
```

### Twin peaks

- given stage = 10
- then die due in ~ 5
- then another die after ~ 5
- then moth due in ~ 12
- then another moth after ~ 10
- then shadow due in ~ 8
- then another shadow after ~ 5
- then glitch due in ~ 14
- then another glitch after ~ 6
- then kinds of danger = 4

```
    @       o
   o o     o o
  o L o   o L o
 o C o o o o C o
b o o S o o o o b
 o o o o L o o o
```

### Bridges

- given stage = 11
- then die due in ~ 5
- then another die after ~ 6
- then moth due in ~ 12
- then another moth after ~ 10
- then comet due in ~ 8
- then another comet after ~ 7
- then kinds of danger = 3

```
   @         o
  o o       o o
 o L o C C o L o
b o o o C o o o b
   o o     o o
```

### Lanterns

- given stage = 12
- then die due in ~ 11
- then another die after ~ 7
- then moth due in ~ 6
- then another moth after ~ 8
- then glitch due in ~ 9
- then another glitch after ~ 5
- then kinds of danger = 3

```
     @
    L L
   L o L
b o L L o b
 L o S o L
  o L L o
   L o L
    o o
     o
```

### Stepping stones

One spring throws onto another.

- given stage = 13
- then die due in ~ 12
- then another die after ~ 6
- then shadow due in ~ 6
- then another shadow after ~ 5
- then glitch due in ~ 8
- then another glitch after ~ 5
- then kinds of danger = 3

```
      @
     o o
    o J o
   o     o
  o J   J o
 b o o o o b
  o o o o o
```

- when hop down left
- when hop down right
- then row = 7
- then column = 11
- then lit = 4

### Grand stair

One spring throws onto a lamp.

- given stage = 14
- then die due in ~ 4
- then another die after ~ 5
- then moth due in ~ 10
- then another moth after ~ 9
- then shadow due in ~ 7
- then another shadow after ~ 5
- then glitch due in ~ 12
- then another glitch after ~ 5
- then comet due in ~ 15
- then another comet after ~ 8
- then kinds of danger = 5

```
        @
       o o
      o L o
     o C C o
  b o o S o o b
   o L o o J o
  o o C o C o o
 o L o o S o L o
```

- given row = 5
- given column = 11
- when hop down right
- wait 0.2
- then row = 8
- then column = 14
- then lit = 4
