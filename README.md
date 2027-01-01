# gml-lint

A linter for GML (GameMaker) code.

## specs for annotations & type checking

It should respect the way Feather works.

- https://manual.gamemaker.io/lts/en/The_Asset_Editors/Code_Editor_Properties/JSDoc_Script_Comments.htm

- https://manual.gamemaker.io/lts/en/The_Asset_Editors/Code_Editor_Properties/Feather_Data_Types.htm

Other annotations that I want to add:

- `@cast`: pretends an expression is of the specified type.

  ```gml
  var x = ""; // @cast {Number}
  show_debug_message(x + 5);
  ```

  TODO: how to figure out what the comment refers to? maybe restrict
  this to specific declaration forms.

- `@var`: allows specifying the type and a documentation for the
    variable. Intended for use in constructor members, but might prove
    useful in general as well.

  ```gml
  r = 10; /// @var {Number} r Circle radius, in meters.
  ```

- `@type`: defines a new type alias

- `@check-type VAR`: checks and reports the type of `VAR` (for debugging)

TODO: explain limitations of the parser (for now I'm gonna stick with
this)
