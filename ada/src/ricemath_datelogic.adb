package body Ricemath_Datelogic is

   function Failure (Argument, Reason : String) return Result is
      R : Result;
      A : constant String := Argument (Argument'First .. Argument'First + Natural'Min (Argument'Length, Max_Text) - 1);
      W : constant String := Reason (Reason'First .. Reason'First + Natural'Min (Reason'Length, Max_Text) - 1);
   begin
      R.State := Failed;
      R.Argument (1 .. A'Length) := A;
      R.Arg_Len := A'Length;
      R.Reason (1 .. W'Length) := W;
      R.Why_Len := W'Length;
      return R;
   end Failure;

   function Argument_Name (R : Result) return String is (R.Argument (1 .. R.Arg_Len));
   function Reason_Text (R : Result) return String is (R.Reason (1 .. R.Why_Len));

   function To_Date_Time (T : Ada.Calendar.Time) return Date_Time is
      Y : Ada.Calendar.Year_Number;
      M : Ada.Calendar.Month_Number;
      D : Ada.Calendar.Day_Number;
      S : Duration;
      Whole : Integer;
      Frac  : Duration;
   begin
      Ada.Calendar.Split (T, Y, M, D, S);
      Whole := Integer (Duration'Max (0.0, S - 0.5 + 0.0));
      --  Round-to-nearest of Integer would round up; take the floor.
      if Duration (Whole) > S then
         Whole := Whole - 1;
      end if;
      Frac := S - Duration (Whole);
      return (Year => Y, Month => M, Day => D,
              Hour => Whole / 3600, Minute => (Whole mod 3600) / 60, Second => Whole mod 60,
              Nano => Integer (Frac * 1_000_000_000));
   end To_Date_Time;

   procedure To_Calendar (D : Date_Time; T : out Ada.Calendar.Time; R : out Result) is
      function Bad (Name, Why : String) return Boolean is
      begin
         R := Failure (Name, Why);
         T := Ada.Calendar.Time_Of (Ada.Calendar.Year_Number'First, 1, 1);
         return True;
      end Bad;
   begin
      R := Success;
      if D.Year not in Integer (Ada.Calendar.Year_Number'First) .. Integer (Ada.Calendar.Year_Number'Last)
        and then Bad ("year", "out of range")
      then
         return;
      elsif D.Month not in 1 .. 12 and then Bad ("month", "out of range") then
         return;
      elsif D.Day not in 1 .. 31 and then Bad ("day", "out of range") then
         return;
      elsif D.Hour not in 0 .. 23 and then Bad ("hour", "out of range") then
         return;
      elsif D.Minute not in 0 .. 59 and then Bad ("minute", "out of range") then
         return;
      elsif D.Second not in 0 .. 59 and then Bad ("second", "out of range") then
         return;
      elsif D.Nano not in 0 .. 999_999_999 and then Bad ("nano", "out of range") then
         return;
      end if;
      T := Ada.Calendar.Time_Of
        (Year => D.Year, Month => D.Month, Day => D.Day,
         Seconds => Duration (D.Hour * 3600 + D.Minute * 60 + D.Second) + Duration (D.Nano) / 1_000_000_000);
   exception
      when Ada.Calendar.Time_Error | Constraint_Error =>
         R := Failure ("day", "not a date");
         T := Ada.Calendar.Time_Of (Ada.Calendar.Year_Number'First, 1, 1);
   end To_Calendar;

   function Present (Now : Ada.Calendar.Time := Ada.Calendar.Clock) return Date_Time is
     (To_Date_Time (Now));

end Ricemath_Datelogic;
