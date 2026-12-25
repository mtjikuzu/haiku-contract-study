New devices send bigger messages. Please add this to the parser:

1. Long lengths. If the length byte is 128 or more, its low 7 bits say how many bytes of length follow (1 to 4, most significant byte first). Any other count is `err toolong`.
2. Firmware fields, type 7, may hold up to 4096 bytes. Every other type may hold up to 1024. Anything larger is `err toolong`, even when the message is also cut short.
3. A new type 8, a group. Its value is itself a row of fields, printed as `8:[...]` with the inner fields separated by single spaces, such as `8:[1:2:aabb 2:0:]`. Groups may sit inside groups, up to 4 deep. Deeper than that is `err badtype`.
