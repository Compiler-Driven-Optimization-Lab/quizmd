// The exported quiz defines, above this template:
//   quiz-fields     a dictionary of text: course, term, date, instructor,
//                   version, and whatever else you pass with --field
//   quiz-solutions  true in an answer key
// and below it calls the functions defined here. Change what they draw as
// you like; keep their names and arguments.

#let quiz-field(name) = quiz-fields.at(name, default: "")

#set page(paper: "a4", margin: quiz-look.margin, numbering: "1 / 1")
#set text(size: quiz-look.size)

#let quiz-rule() = line(length: 100%, stroke: 0.5pt)

// The top of the first page.
#let quiz-header(title: [], total: []) = {
  let version = if quiz-field("version") != "" { "Version " + quiz-field("version") } else { "" }
  let above = (quiz-field("course"), quiz-field("term")).filter(x => x != "")
  let below = (quiz-field("instructor"), quiz-field("date"), version).filter(x => x != "")
  set align(center)
  if above.len() > 0 { block(below: 0.6em, smallcaps(above.join(" · "))) }
  block(below: 0.6em, text(size: 1.55em, weight: "bold", title))
  if below.len() > 0 { block(below: 0.6em, below.join(" · ")) }
  block(below: 0.8em, emph(total))
  if quiz-look.name-line and not quiz-solutions {
    v(0.8em)
    grid(
      columns: (auto, 3fr, auto, 1fr), column-gutter: 0.5em, align: bottom,
      [Name:], line(length: 100%, stroke: 0.5pt), [ID:], line(length: 100%, stroke: 0.5pt),
    )
    v(0.4em)
  }
}

// A pool: the sentence that says how many of its questions a student gets.
#let quiz-pool(note) = { quiz-rule(); emph(note) }
#let quiz-pool-end() = quiz-rule()

// The title of a text region.
#let quiz-text-title(body) = block(below: 0.6em, strong(body))

// One question: its number, its points as words, and everything in it.
#let quiz-question(number, points, body) = block(width: 100%, below: quiz-look.gap * 2, {
  if quiz-look.points-right {
    block(below: 0.6em, grid(columns: (1fr, auto), strong[#number.], emph(points)))
  } else {
    block(below: 0.6em)[#strong[#number.] #h(0.4em) #emph[(#points)]]
  }
  body
})

// Choices: each is (correct, letter, text). `correct` is true only in an
// answer key.
#let quiz-choices(multiple: false, ..choices) = grid(
  columns: (auto, auto, 1fr), column-gutter: 0.5em, row-gutter: quiz-look.gap,
  ..choices.pos().map(choice => {
    let (correct, letter, body) = choice
    let fill = if correct { black } else { none }
    let mark = if multiple {
      box(width: 0.8em, height: 0.8em, stroke: 0.5pt, fill: fill)
    } else {
      box(circle(radius: 0.4em, stroke: 0.5pt, fill: fill))
    }
    (mark, [(#letter)], body)
  }).flatten()
)

// Ruled lines to write an answer on.
#let quiz-lines(n) = for _ in range(n) {
  v(quiz-look.line)
  line(length: 100%, stroke: 0.4pt)
}

// An answer, feedback or a solution: in an answer key only.
#let quiz-note(label, body) = block(fill: luma(235), inset: 6pt, radius: 3pt, width: 100%)[#strong[#label.] #body]

// A blank in the text: empty, or holding its answer in an answer key.
#let quiz-blank(body) = if body == [] {
  box(width: 3cm, height: 0.9em, stroke: (bottom: 0.5pt))
} else {
  underline[~#body~]
}
