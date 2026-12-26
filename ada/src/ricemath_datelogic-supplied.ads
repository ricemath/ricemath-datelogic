--  Module supplied: which fields a text supplies, written from the Rust module src/parse_text/supplied.rs.
--  `parse_pattern` is not ported (reason in ada/README.md). Every function gives a result and raises no
--  exception for a bad input; the Rust functions reject no text, so the Status is always Ok.
package Ricemath_Datelogic.Supplied is

   type Date_Flags is array (1 .. 2) of Boolean;   --  month, day
   type Time_Flags is array (1 .. 3) of Boolean;   --  hour, minute, second

   type Date_Flags_Result is record
      Status : Result := Success;
      Value  : Date_Flags := [others => True];
   end record;

   type Time_Flags_Result is record
      Status : Result := Success;
      Value  : Time_Flags := [others => True];
   end record;

   function Date_Text_Flags (Text : String) return Date_Flags_Result;
   function Time_Text_Flags (Text : String) return Time_Flags_Result;

end Ricemath_Datelogic.Supplied;
