package body Ricemath_Datelogic.Calendar is

   Year_Limit        : constant Int := 1_000_000_000;
   Short_Year_Window : constant Int := 89;
   Epoch_Day_Number  : constant Int := 719_163;
   Day_Seconds       : constant Int := 86_400;

   Bad_Args : constant String := "SetInvalidArguments";
   Bad_Date : constant String := "SetInvalidDate";
   Bad_Time : constant String := "SetInvalidTimeArgument";

   function Fail_Int (Name, Kind : String) return Int_Result is ((Status => Failure (Name, Kind), Value => 0));
   function Fail_Triple (Name, Kind : String) return Triple_Result is
     ((Status => Failure (Name, Kind), A | B | C => 0, Found => False));

   function Floor_Div (X, Y : Int) return Int is
     (if X >= 0 then X / Y else -((-X + Y - 1) / Y));

   function Is_Leap_Year (Year : Int) return Boolean is
     (Year mod 4 = 0 and then (Year mod 100 /= 0 or else Year mod 400 = 0));

   function Days_In_Year (Year : Int) return Natural is (if Is_Leap_Year (Year) then 366 else 365);

   function Length_Of (Year, Month : Int) return Natural is
     (case Month is
        when 1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        when 4 | 6 | 9 | 11 => 30,
        when others => (if Is_Leap_Year (Year) then 29 else 28));

   function Days_In_Month (Year, Month : Int) return Int_Result is
   begin
      if Month not in 1 .. 12 then
         return Fail_Int ("month", Bad_Args);
      end if;
      return (Status => Success, Value => Int (Length_Of (Year, Month)));
   end Days_In_Month;

   function Days_In_All_Months (Year : Int) return Month_Lengths is
      L : Month_Lengths;
   begin
      for M in L'Range loop
         L (M) := Length_Of (Year, Int (M));
      end loop;
      return L;
   end Days_In_All_Months;

   function Expand_Short_Year (Two_Digits, Current_Year : Int) return Int_Result is
      Start : Int;
   begin
      if Two_Digits not in 0 .. 99 then
         return Fail_Int ("two_digits", Bad_Args);
      elsif Current_Year not in -Year_Limit .. Year_Limit then
         return Fail_Int ("current_year", Bad_Args);
      end if;
      Start := Current_Year - Short_Year_Window;
      return (Status => Success, Value => Start + (Two_Digits - Start) mod 100);
   end Expand_Short_Year;

   function Check_Date (Year, Month, Day : Int) return Boolean is
     (Year in -Year_Limit .. Year_Limit and then Month in 1 .. 12
      and then Day in 1 .. Int (Length_Of (Year, Month)));

   function Day_Number (Year, Month, Day : Int) return Int_Result is
      Y, Era, Year_Of_Era, Shifted, Day_Of_Year, Day_Of_Era : Int;
   begin
      if not Check_Date (Year, Month, Day) then
         return Fail_Int ("date", Bad_Date);
      end if;
      Y := (if Month <= 2 then Year - 1 else Year);
      Era := Floor_Div (Y, 400);
      Year_Of_Era := Y - Era * 400;
      Shifted := (Month + 9) mod 12;
      Day_Of_Year := (153 * Shifted + 2) / 5 + Day - 1;
      Day_Of_Era := Year_Of_Era * 365 + Year_Of_Era / 4 - Year_Of_Era / 100 + Day_Of_Year;
      return (Status => Success, Value => Era * 146_097 + Day_Of_Era - 305);
   end Day_Number;

   function Date_Of_Day_Number (Number : Int) return Triple_Result is
      Z, Era, Day_Of_Era, Year_Of_Era, Day_Of_Year, Shifted, Day, Month : Int;
   begin
      if Number not in -Year_Limit * 366 .. Year_Limit * 366 then
         return Fail_Triple ("number", Bad_Args);
      end if;
      Z := Number + 305;
      Era := Floor_Div (Z, 146_097);
      Day_Of_Era := Z - Era * 146_097;
      Year_Of_Era := (Day_Of_Era - Day_Of_Era / 1460 + Day_Of_Era / 36_524 - Day_Of_Era / 146_096) / 365;
      Day_Of_Year := Day_Of_Era - (365 * Year_Of_Era + Year_Of_Era / 4 - Year_Of_Era / 100);
      Shifted := (5 * Day_Of_Year + 2) / 153;
      Day := Day_Of_Year - (153 * Shifted + 2) / 5 + 1;
      Month := (if Shifted < 10 then Shifted + 3 else Shifted - 9);
      return (Status => Success, A => Year_Of_Era + Era * 400 + (if Month <= 2 then 1 else 0),
              B => Month, C => Day, Found => True);
   end Date_Of_Day_Number;

   function Weekday (Year, Month, Day : Int) return Int_Result is
      N     : constant Int_Result := Day_Number (Year, Month, Day);
      Shift : Int := 0;
      Before : Int;
   begin
      if N.Status.State /= Ok then
         return N;
      end if;
      if Year < 1 then
         Before := Year - 1;
         --  Rust truncating division minus floor division, term by term.
         Shift := (Before / 4 - Floor_Div (Before, 4)) - (Before / 100 - Floor_Div (Before, 100))
           + (Before / 400 - Floor_Div (Before, 400));
      end if;
      return (Status => Success, Value => (N.Value - 1 + Shift) mod 7 + 1);
   end Weekday;

   function Is_Valid_Clock (Hour, Minute, Second : Int) return Boolean is
     ((Hour in 0 .. 23 and then Minute in 0 .. 59 and then Second in 0 .. 59)
      or else (Hour = 24 and then Minute = 0 and then Second = 0));

   function Epoch_Seconds (Year, Month, Day, Hour, Minute, Second : Int) return Int_Result is
      N : Int_Result;
      S : Int;
   begin
      if Year not in 1 .. 9999 then
         return Fail_Int ("year", Bad_Date);
      end if;
      N := Day_Number (Year, Month, Day);
      if N.Status.State /= Ok then
         return N;
      end if;
      if not Is_Valid_Clock (Hour, Minute, Second) then
         return Fail_Int ("time", Bad_Time);
      end if;
      S := (N.Value - Epoch_Day_Number) * Day_Seconds + Hour * 3600 + Minute * 60 + Second;
      if S > Max_Epoch_Seconds then
         return Fail_Int ("date", Bad_Date);
      end if;
      return (Status => Success, Value => S);
   end Epoch_Seconds;

   function Civil_From_Epoch (Seconds : Int) return Fields_Result is
      Days, Rest : Int;
      D : Triple_Result;
   begin
      if Seconds not in Min_Epoch_Seconds .. Max_Epoch_Seconds then
         return (Status => Failure ("seconds", Bad_Args), Value => [others => 0]);
      end if;
      Days := Floor_Div (Seconds, Day_Seconds);
      Rest := Seconds mod Day_Seconds;
      D := Date_Of_Day_Number (Days + Epoch_Day_Number);
      return (Status => Success,
              Value => [D.A, D.B, D.C, Rest / 3600, Rest mod 3600 / 60, Rest mod 60]);
   end Civil_From_Epoch;

   function Is_Valid_Date_Time (Year, Month, Day, Hour, Minute, Second : Int) return Boolean is
     (Year in 1 .. 9999 and then Month in 1 .. 12
      and then Day in 1 .. Int (Length_Of (Year, Month)) and then Is_Valid_Clock (Hour, Minute, Second));

   function Day_Of_Year (Year, Month, Day : Int) return Int_Result is
      N : constant Int_Result := Day_Number (Year, Month, Day);
      F : constant Int_Result := Day_Number (Year, 1, 1);
   begin
      if N.Status.State /= Ok then
         return N;
      end if;
      return (Status => Success, Value => N.Value - F.Value + 1);
   end Day_Of_Year;

   function Date_Of_Ordinal (Year, Ordinal : Int) return Triple_Result is
      Left : Int := Ordinal;
   begin
      if Year not in -Year_Limit .. Year_Limit or else Ordinal < 1 or else Ordinal > Int (Days_In_Year (Year)) then
         return Fail_Triple ("ordinal", Bad_Args);
      end if;
      for M in 1 .. 12 loop
         if Left <= Int (Length_Of (Year, Int (M))) then
            return (Status => Success, A => Int (M), B => Left, C => 0, Found => True);
         end if;
         Left := Left - Int (Length_Of (Year, Int (M)));
      end loop;
      return Fail_Triple ("ordinal", Bad_Args);
   end Date_Of_Ordinal;

   function Nth (Year, N, Weekday_Number, Month : Int; Whole_Year : Boolean) return Triple_Result is
      First_Month, Length, First_Weekday, First, Last, Offset : Int;
      W : Int_Result;
      D : Triple_Result;
   begin
      if Year not in 1 .. 9999 or else N = 0 or else Weekday_Number not in 1 .. 7 then
         return Fail_Triple ("arguments", Bad_Args);
      end if;
      if Whole_Year then
         First_Month := 1;
         Length := Int (Days_In_Year (Year));
      else
         if Month not in 1 .. 12 then
            return Fail_Triple ("month", Bad_Args);
         end if;
         First_Month := Month;
         Length := Int (Length_Of (Year, Month));
      end if;
      if N not in -53 .. 53 then
         return (Status => Success, A | B | C => 0, Found => False);
      end if;
      W := Weekday (Year, First_Month, 1);
      First_Weekday := W.Value;
      First := (Weekday_Number - First_Weekday) mod 7;
      if N > 0 then
         Offset := First + 7 * (N - 1);
      else
         Last := First + (Length - 1 - First) / 7 * 7;
         Offset := Last + 7 * (N + 1);
      end if;
      if Offset < 0 or else Offset >= Length then
         return (Status => Success, A | B | C => 0, Found => False);
      end if;
      if Whole_Year then
         D := Date_Of_Ordinal (Year, Offset + 1);
         return (Status => Success, A => Year, B => D.A, C => D.B, Found => True);
      end if;
      return (Status => Success, A => Year, B => Month, C => Offset + 1, Found => True);
   end Nth;

   function Nth_Weekday (Year, N, Weekday_Number, Month : Int) return Triple_Result is
     (Nth (Year, N, Weekday_Number, Month, Whole_Year => False));

   function Nth_Weekday_In_Year (Year, N, Weekday_Number : Int) return Triple_Result is
     (Nth (Year, N, Weekday_Number, 0, Whole_Year => True));

end Ricemath_Datelogic.Calendar;
