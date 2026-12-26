--  Module arithmetic (part): the functions that need no Context, Schedule or zone data, written
--  from the Rust module src/arithmetic.rs. Every function gives a result and raises no exception.
--  An instant is given as seconds from 1970-01-01 00:00:00 UTC (the epoch of module calendar).
with Ricemath_Datelogic.Calendar;

package Ricemath_Datelogic.Arithmetic is

   type Calc_Mode is (Exact, Semi, Approx, Business, Business_Semi, Business_Approx);

   type Mode_Result is record
      Found : Boolean := False;   --  False stands for "none" (an unknown name)
      Value : Calc_Mode := Exact;
   end record;

   --  An interval: years, months, weeks, days, hours, minutes, seconds.
   type Interval_Fields is array (1 .. 7) of Calendar.Int;

   type Instant_Result is record
      Status  : Result := Success;
      Seconds : Calendar.Int := 0;
   end record;

   --  CalcMode::from_name
   function From_Name (Name : String) return Mode_Result;
   --  check_size: SetInvalidArguments when a field is larger than the limit of its unit.
   function Check_Size (Interval : Interval_Fields) return Result;
   --  range_interrupts
   function Range_Interrupts (Interval : Interval_Fields; Subtract : Boolean) return Boolean;
   --  add_fields: add (or subtract) the seven fields to an instant.
   function Add_Fields (Seconds : Calendar.Int; Fields : Interval_Fields; Subtract : Boolean)
     return Instant_Result;

end Ricemath_Datelogic.Arithmetic;
