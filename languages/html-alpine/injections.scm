; ── Inject JS into x-* attribute values ──────────────────────────────────────
(attribute
  (attribute_name) @_attr
  (#match? @_attr "^x-data$|^x-init$|^x-show$|^x-if$|^x-for$|^x-effect$|^x-text$|^x-html$|^x-modelable$|^x-intersect$")
  (quoted_attribute_value
    (attribute_value) @injection.content)
  (#set! injection.language "javascript")
  (#set! injection.include-unnamed-children true))

; x-bind:* and x-model
(attribute
  (attribute_name) @_attr
  (#match? @_attr "^x-bind|^x-model")
  (quoted_attribute_value
    (attribute_value) @injection.content)
  (#set! injection.language "javascript")
  (#set! injection.include-unnamed-children true))

; x-on:*
(attribute
  (attribute_name) @_attr
  (#match? @_attr "^x-on")
  (quoted_attribute_value
    (attribute_value) @injection.content)
  (#set! injection.language "javascript")
  (#set! injection.include-unnamed-children true))

; Shorthand @event="..."
(attribute
  (attribute_name) @_attr
  (#match? @_attr "^@")
  (quoted_attribute_value
    (attribute_value) @injection.content)
  (#set! injection.language "javascript")
  (#set! injection.include-unnamed-children true))

; Shorthand :attr="..."
(attribute
  (attribute_name) @_attr
  (#match? @_attr "^:")
  (quoted_attribute_value
    (attribute_value) @injection.content)
  (#set! injection.language "javascript")
  (#set! injection.include-unnamed-children true))
