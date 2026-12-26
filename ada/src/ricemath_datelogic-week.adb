package body Ricemath_Datelogic.Week is
   use Calendar;

   function Lower (S : String) return String is
      R : String := S;
   begin
      for C of R loop
         if C in 'A' .. 'Z' then
            C := Character'Val (Character'Pos (C) + 32);
         end if;
      end loop;
      return R;
   end Lower;

   --  Euclidean remainder for a positive divisor.
   function Modulo (A, B : Int) return Int is
      R : constant Int := A rem B;
   begin
      return (if R < 0 then R + B else R);
   end Modulo;

   function Floor_Div (A, B : Int) return Int is ((A - Modulo (A, B)) / B);

   subtype Int is Calendar.Int;

   function Bad_Int (Argument, Reason : String) return Int_Result is
     (Status => Failure (Argument, Reason), Value => 0);

   function Bad_Triple (Argument, Reason : String) return Triple_Result is
     (Status => Failure (Argument, Reason), others => <>);

   function Parse_Rule (Text : String) return Rule_Result is
      L : constant String := Lower (Text);
      function Digit_After (Prefix : String) return Int is
      begin
         if L'Length = Prefix'Length + 1 and then L (L'First .. L'First + Prefix'Length - 1) = Prefix
           and then L (L'Last) in '1' .. '7'
         then
            return Character'Pos (L (L'Last)) - Character'Pos ('0');
         end if;
         return 0;
      end Digit_After;
   begin
      if L = "firstweekday" then
         return (Value => (First_Weekday, 0), others => <>);
      elsif Digit_After ("jan") > 0 then
         return (Value => (January, Digit_After ("jan")), others => <>);
      elsif Digit_After ("dow") > 0 then
         return (Value => (Weekday_Of_January, Digit_After ("dow")), others => <>);
      end if;
      return (Status => Failure ("rule", "SetUnknownOption"), Value => <>);
   end Parse_Rule;

   function Make_Rules (First_Weekday : Int; Rule : Week_One_Rule) return Rules_Result is
   begin
      if First_Weekday not in 1 .. 7 then
         return (Status => Failure ("first_weekday", "SetUnknownOption"), Value => <>);
      end if;
      return (Value => (First_Weekday, Rule), others => <>);
   end Make_Rules;

   function With_First_Weekday (Rules : Week_Rules; First_Weekday : Int) return Rules_Result is
     (Make_Rules (First_Weekday, Rules.Rule));

   function Week_Year_Start_Number (Rules : Week_Rules; Year : Int) return Int_Result is
      W    : constant Int_Result := Weekday (Year, 1, 1);
      Jan1, Target, Target_Weekday : Int;
      D    : Int_Result;
   begin
      if W.Status.State = Failed then
         return W;
      end if;
      Jan1 := W.Value;
      case Rules.Rule.Kind is
         when January            => Target := Rules.Rule.N;
         when Weekday_Of_January => Target := 1 + Modulo (Rules.Rule.N - Jan1, 7);
         when First_Weekday      => Target := 1 + Modulo (Rules.First_Weekday - Jan1, 7);
      end case;
      Target_Weekday := Modulo (Jan1 - 1 + Target - 1, 7) + 1;
      D := Day_Number (Year, 1, Target);
      if D.Status.State = Failed then
         return D;
      end if;
      return (Value => D.Value - Modulo (Target_Weekday - Rules.First_Weekday, 7), others => <>);
   end Week_Year_Start_Number;

   function Week_Year_Start (Rules : Week_Rules; Year : Int) return Triple_Result is
      N : constant Int_Result := Week_Year_Start_Number (Rules, Year);
   begin
      return (if N.Status.State = Failed then (Status => N.Status, others => <>)
              else Date_Of_Day_Number (N.Value));
   end Week_Year_Start;

   function Weeks_In_Year (Rules : Week_Rules; Year : Int) return Int_Result is
   begin
      if Year = Int'Last then
         return Bad_Int ("year", "SetInvalidDate");
      end if;
      declare
         Next  : constant Int_Result := Week_Year_Start_Number (Rules, Year + 1);
         Start : constant Int_Result := Week_Year_Start_Number (Rules, Year);
      begin
         if Next.Status.State = Failed then
            return Next;
         elsif Start.Status.State = Failed then
            return Start;
         end if;
         return (Value => Floor_Div (Next.Value - Start.Value, 7), others => <>);
      end;
   end Weeks_In_Year;

   function Week_Pair (Rules : Week_Rules; Year, Month, Day : Int) return Triple_Result is
      Number : constant Int_Result := Day_Number (Year, Month, Day);
   begin
      if Number.Status.State = Failed then
         return Bad_Triple (Argument_Name (Number.Status), Reason_Text (Number.Status));
      end if;
      declare
         Next_Start : constant Int_Result := Week_Year_Start_Number (Rules, Year + 1);
         This_Start : constant Int_Result := Week_Year_Start_Number (Rules, Year);
         Week_Year  : Int := Year;
      begin
         if Next_Start.Status.State = Failed then
            return Bad_Triple (Argument_Name (Next_Start.Status), Reason_Text (Next_Start.Status));
         elsif This_Start.Status.State = Failed then
            return Bad_Triple (Argument_Name (This_Start.Status), Reason_Text (This_Start.Status));
         end if;
         if Number.Value >= Next_Start.Value then
            Week_Year := Year + 1;
         elsif Number.Value < This_Start.Value then
            Week_Year := Year - 1;
         end if;
         declare
            Start : constant Int_Result := Week_Year_Start_Number (Rules, Week_Year);
         begin
            if Start.Status.State = Failed then
               return Bad_Triple (Argument_Name (Start.Status), Reason_Text (Start.Status));
            end if;
            return (A => Week_Year, B => Floor_Div (Number.Value - Start.Value, 7) + 1, others => <>);
         end;
      end;
   end Week_Pair;

   function Week_In_Calendar_Year (Rules : Week_Rules; Year, Month, Day : Int) return Int_Result is
      Number : constant Int_Result := Day_Number (Year, Month, Day);
   begin
      if Number.Status.State = Failed then
         return Number;
      end if;
      declare
         Next_Start : constant Int_Result := Week_Year_Start_Number (Rules, Year + 1);
         Start      : constant Int_Result := Week_Year_Start_Number (Rules, Year);
      begin
         if Next_Start.Status.State = Failed then
            return Next_Start;
         elsif Number.Value >= Next_Start.Value then
            return (Value => 53, others => <>);
         elsif Start.Status.State = Failed then
            return Start;
         elsif Number.Value < Start.Value then
            return (Value => 0, others => <>);
         end if;
         return (Value => Floor_Div (Number.Value - Start.Value, 7) + 1, others => <>);
      end;
   end Week_In_Calendar_Year;

   function Week_Start (Rules : Week_Rules; Week_Year, Week : Int) return Triple_Result is
   begin
      if Week not in 1 .. 53 then
         return Bad_Triple ("week", "SetInvalidArguments");
      end if;
      declare
         Start : constant Int_Result := Week_Year_Start_Number (Rules, Week_Year);
      begin
         if Start.Status.State = Failed then
            return Bad_Triple (Argument_Name (Start.Status), Reason_Text (Start.Status));
         end if;
         return Date_Of_Day_Number (Start.Value + (Week - 1) * 7);
      end;
   end Week_Start;

end Ricemath_Datelogic.Week;
