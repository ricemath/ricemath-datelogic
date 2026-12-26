--  Date logic for Ada, written from the Rust functions of ricemath-datelogic (not a binding).
--  Each function gives a Result record and raises no exception for a bad input.
with Ada.Calendar;

package Ricemath_Datelogic is

   type Status is (Ok, Failed);

   Max_Text : constant := 64;

   --  The common result of a function: a status, the argument and the reason.
   type Result is record
      State    : Status := Ok;
      Argument : String (1 .. Max_Text) := [others => ' '];
      Arg_Len  : Natural := 0;
      Reason   : String (1 .. Max_Text) := [others => ' '];
      Why_Len  : Natural := 0;
   end record;

   Success : constant Result := (others => <>);

   function Failure (Argument, Reason : String) return Result;
   function Argument_Name (R : Result) return String;
   function Reason_Text (R : Result) return String;

   --  The library date and time: civil fields, no zone.
   type Date_Time is record
      Year   : Integer := 1970;
      Month  : Integer := 1;
      Day    : Integer := 1;
      Hour   : Integer := 0;
      Minute : Integer := 0;
      Second : Integer := 0;
      Nano   : Integer := 0;
   end record;

   --  The range that Ada.Calendar supports.
   function To_Date_Time (T : Ada.Calendar.Time) return Date_Time;
   procedure To_Calendar (D : Date_Time; T : out Ada.Calendar.Time; R : out Result);

   --  Settings, given in the way of the language: named aggregates with defaults.
   type Date_Order is (Day_Month_Year, Month_Day_Year, Year_Month_Day);
   type Weekday_Set is array (1 .. 7 ) of Boolean;
   type Settings is record
      Language    : String (1 .. 16) := "english         ";
      Order       : Date_Order := Year_Month_Day;
      Working_Day : Weekday_Set := [1 .. 5 => True, others => False];
      --  Holidays: the number of days in the list is Holiday_Count.
      Holiday_Count : Natural := 0;
   end record;

   --  The present time is an argument. When the caller leaves it out, the clock of the system is used.
   function Present (Now : Ada.Calendar.Time := Ada.Calendar.Clock) return Date_Time;

end Ricemath_Datelogic;
