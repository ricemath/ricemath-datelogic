--  Module calendar: the Gregorian calendar functions, written from the Rust module
--  src/calendar.rs. Every function gives a result and raises no exception for a bad input.
package Ricemath_Datelogic.Calendar is

   subtype Int is Long_Long_Integer;

   type Int_Result is record
      Status : Result := Success;
      Value  : Int := 0;
   end record;

   type Triple_Result is record
      Status  : Result := Success;
      A, B, C : Int := 0;
      --  Found is False when the answer is "none" (nth_weekday only).
      Found   : Boolean := True;
   end record;

   type Fields is array (1 .. 6) of Int;
   type Fields_Result is record
      Status : Result := Success;
      Value  : Fields := [others => 0];
   end record;

   type Month_Lengths is array (1 .. 12) of Natural;

   Min_Epoch_Seconds : constant Int := -62_135_596_800;
   Max_Epoch_Seconds : constant Int := 253_402_300_799;

   function Is_Leap_Year (Year : Int) return Boolean;
   function Days_In_Year (Year : Int) return Natural;
   function Days_In_Month (Year, Month : Int) return Int_Result;
   function Days_In_All_Months (Year : Int) return Month_Lengths;
   function Expand_Short_Year (Two_Digits, Current_Year : Int) return Int_Result;
   function Day_Number (Year, Month, Day : Int) return Int_Result;
   function Date_Of_Day_Number (Number : Int) return Triple_Result;
   function Weekday (Year, Month, Day : Int) return Int_Result;
   function Epoch_Seconds (Year, Month, Day, Hour, Minute, Second : Int) return Int_Result;
   function Civil_From_Epoch (Seconds : Int) return Fields_Result;
   function Is_Valid_Date_Time (Year, Month, Day, Hour, Minute, Second : Int) return Boolean;
   function Is_Valid_Clock (Hour, Minute, Second : Int) return Boolean;
   function Day_Of_Year (Year, Month, Day : Int) return Int_Result;
   --  Date_Of_Ordinal gives the month in A and the day in B.
   function Date_Of_Ordinal (Year, Ordinal : Int) return Triple_Result;
   --  Month = 0 stands for "no month" (the whole year). Found is False for "none".
   function Nth_Weekday (Year, N, Weekday_Number, Month : Int) return Triple_Result;
   function Nth_Weekday_In_Year (Year, N, Weekday_Number : Int) return Triple_Result;

end Ricemath_Datelogic.Calendar;
