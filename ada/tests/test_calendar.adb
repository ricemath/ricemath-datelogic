with Ada.Characters.Latin_1;
with Ada.Containers.Indefinite_Vectors;
with Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Datelogic.Calendar;

package body Test_Calendar is
   use AUnit.Assertions;
   use Ricemath_Datelogic;
   use Ricemath_Datelogic.Calendar;
   use type Ada.Containers.Count_Type;

   package Cells is new Ada.Containers.Indefinite_Vectors (Positive, String);

   Replayed : Natural := 0;

   function Trim (S : String) return String is (Ada.Strings.Fixed.Trim (S, Ada.Strings.Both));

   function Split (Line : String; Sep : Character) return Cells.Vector is
      V     : Cells.Vector;
      First : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = Sep then
            V.Append (Trim (Line (First .. I - 1)));
            First := I + 1;
         end if;
      end loop;
      V.Append (Trim (Line (First .. Line'Last)));
      return V;
   end Split;

   --  The cells of a table row, without the empty cell before the first bar.
   function Row_Cells (Line : String) return Cells.Vector is
      V : constant Cells.Vector := Split (Trim (Line), '|');
      R : Cells.Vector;
   begin
      for I in V.First_Index + 1 .. V.Last_Index loop
         R.Append (V (I));
      end loop;
      if not R.Is_Empty and then R.Last_Element = "" then
         R.Delete_Last;
      end if;
      return R;
   end Row_Cells;

   procedure Open_Feature (F : in out Ada.Text_IO.File_Type; Path : String) is
   begin
      begin
         Ada.Text_IO.Open (F, Ada.Text_IO.In_File, "../spec/features/" & Path);
      exception
         when Ada.Text_IO.Name_Error =>
            Ada.Text_IO.Open (F, Ada.Text_IO.In_File, "../../spec/features/" & Path);
      end;
   end Open_Feature;

   --  Table rows of a feature file (not the headers: a header starts with a lower-case word).
   function Rows (Path : String) return Cells.Vector is
      F : Ada.Text_IO.File_Type;
      V : Cells.Vector;
   begin
      Open_Feature (F, Path);
      while not Ada.Text_IO.End_Of_File (F) loop
         declare
            L : constant String := Trim (Ada.Text_IO.Get_Line (F));
         begin
            if L'Length > 2 and then L (L'First) = '|' then
               V.Append (L);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (F);
      return V;
   end Rows;

   function Is_Header (C : Cells.Vector) return Boolean is
     (C.Is_Empty or else C.First_Element = "case" or else C.First_Element = "year");

   function Is_Int (S : String) return Boolean is
      T : constant String := (if S'Length > 1 and then S (S'First) = '"' then S (S'First + 1 .. S'Last - 1) else S);
      Start : Positive;
   begin
      if T'Length = 0 then
         return False;
      end if;
      Start := (if T (T'First) = '-' then T'First + 1 else T'First);
      if Start > T'Last then
         return False;
      end if;
      for I in Start .. T'Last loop
         if T (I) not in '0' .. '9' then
            return False;
         end if;
      end loop;
      return True;
   end Is_Int;

   function To_Int (S : String) return Int is
     (Int'Value ((if S (S'First) = '"' then S (S'First + 1 .. S'Last - 1) else S)));

   --  Arguments "[a, [b, c]]" as a flat list of tokens.
   function Args (S : String) return Cells.Vector is
      Flat : String := S;
   begin
      for C of Flat loop
         if C = '[' or else C = ']' then
            C := ' ';
         end if;
      end loop;
      return (if Trim (Flat) = "" then Cells.Empty_Vector else Split (Trim (Flat), ','));
   end Args;

   function All_Int (V : Cells.Vector) return Boolean is
   begin
      for X of V loop
         if not Is_Int (X) then
            return False;
         end if;
      end loop;
      return True;
   end All_Int;

   function Expected_Number (S : String) return Int is (Int'Value (S (S'First + 7 .. S'Last)));

   function Starts (S, P : String) return Boolean is (S'Length >= P'Length and then S (S'First .. S'First + P'Length - 1) = P);

   procedure Check_Length (Year, Month : Int; Expect : Int; Id : String) is
      R : constant Int_Result := Days_In_Month (Year, Month);
   begin
      Assert (R.Status.State = Ok and then R.Value = Expect, Id);
      Replayed := Replayed + 1;
   end Check_Length;

   procedure Month_Length_Rows (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      for Line of Rows ("calendar-lengths/month-lengths.feature") loop
         declare
            C : constant Cells.Vector := Row_Cells (Line);
         begin
            if not Is_Header (C) and then C.Last_Index >= 5 and then Starts (C (5), "number ") then
               Check_Length (To_Int (C (3)), To_Int (C (4)), Expected_Number (C (5)), C (1));
            end if;
         end;
      end loop;
      for Line of Rows ("calendar-lengths/edge-lengths.feature") loop
         declare
            C : constant Cells.Vector := Row_Cells (Line);
         begin
            if not Is_Header (C) and then C.Last_Index = 5 then
               declare
                  A : constant Cells.Vector := Args (C (4));
                  Text : constant Boolean := C (2) = "text";
               begin
                  Check_Length (To_Int (A (if Text then 2 else 1)), To_Int (A (if Text then 1 else 2)),
                                To_Int (C (5)), C (1));
               end;
            end if;
         end;
      end loop;
      for Line of Rows ("calendar-lengths/year-lengths.feature") loop
         declare
            C : constant Cells.Vector := Row_Cells (Line);
         begin
            if not Is_Header (C) and then C.Last_Index = 4 then
               Assert (Int (Days_In_Year (To_Int (C (3)))) = Expected_Number (C (4)), C (1));
               Replayed := Replayed + 1;
            end if;
         end;
      end loop;
   end Month_Length_Rows;

   --  "calendar.days-in-month" and "calendar.days-in-year" of the table of unusual arguments.
   procedure Unusual_Rows (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      for Line of Rows ("calendar-lengths/unusual-arguments.feature") loop
         declare
            C : constant Cells.Vector := Row_Cells (Line);
         begin
            if not Is_Header (C) and then C.Last_Index >= 7 and then C (7) /= "short-year" then
               declare
                  A      : constant Cells.Vector := Args (C (5));
                  Text   : constant Boolean := C (2) = "text";
                  Reject : constant Boolean := Starts (C (6), "the request is rejected");
                  Op     : constant String := C (4);
               begin
                  if Op = "calendar.days-in-month" then
                     if A.Length /= 2 or else not All_Int (A) then
                        Assert (Reject, C (1) & " must be rejected");
                     else
                        declare
                           R : constant Int_Result :=
                             Days_In_Month (To_Int (A (if Text then 2 else 1)), To_Int (A (if Text then 1 else 2)));
                        begin
                           if Reject then
                              Assert (R.Status.State = Failed, C (1));
                           else
                              Assert (R.Status.State = Ok and then R.Value = Expected_Number (C (6)), C (1));
                           end if;
                        end;
                     end if;
                     Replayed := Replayed + 1;
                  elsif Op = "calendar.days-in-year" then
                     if A.Length /= 1 or else not All_Int (A) then
                        Assert (Reject, C (1) & " must be rejected");
                     else
                        Assert (Int (Days_In_Year (To_Int (A (1)))) = Expected_Number (C (6)), C (1));
                     end if;
                     Replayed := Replayed + 1;
                  end if;
               end;
            end if;
         end;
      end loop;
   end Unusual_Rows;

   function Date_Time_Fields (S : String) return Fields is
     ([Int'Value (S (S'First .. S'First + 3)), Int'Value (S (S'First + 5 .. S'First + 6)),
       Int'Value (S (S'First + 8 .. S'First + 9)), Int'Value (S (S'First + 11 .. S'First + 12)),
       Int'Value (S (S'First + 14 .. S'First + 15)), Int'Value (S (S'First + 17 .. S'First + 18))]);

   procedure Epoch_Rows (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      for Line of Rows ("epoch/epoch.feature") loop
         declare
            C : constant Cells.Vector := Row_Cells (Line);
         begin
            if not Is_Header (C) and then C.Last_Index = 5 then
               declare
                  F : constant Fields := Date_Time_Fields (C (4));
                  R : constant Int_Result := Epoch_Seconds (F (1), F (2), F (3), F (4), F (5), F (6));
               begin
                  Assert (R.Status.State = Ok and then R.Value = To_Int (C (5)), C (1));
                  Replayed := Replayed + 1;
               end;
            elsif not Is_Header (C) and then C.Last_Index = 3 then
               declare
                  R : constant Fields_Result := Civil_From_Epoch (To_Int (C (2)));
               begin
                  Assert (R.Status.State = Ok and then R.Value = Date_Time_Fields (C (3)), C (1));
                  Replayed := Replayed + 1;
               end;
            end if;
         end;
      end loop;
      for Line of Rows ("epoch/epoch-edges.feature") loop
         declare
            C : constant Cells.Vector := Row_Cells (Line);
         begin
            if Is_Header (C) then
               null;
            elsif C.Last_Index = 5 then
               declare
                  A : constant Cells.Vector := Args (C (4));
                  P : constant Boolean := C (2) = "text";
               begin
                  if A.Length = 6 and then All_Int (A) then
                     declare
                        V : array (1 .. 6) of Int;
                        R : Int_Result;
                     begin
                        for I in V'Range loop
                           V (I) := To_Int (A (I));
                        end loop;
                        R := (if P then Epoch_Seconds (V (3), V (1), V (2), V (4), V (5), V (6))
                              else Epoch_Seconds (V (1), V (2), V (3), V (4), V (5), V (6)));
                        Assert (R.Status.State = Ok and then R.Value = To_Int (C (5)), C (1));
                        Replayed := Replayed + 1;
                     end;
                  end if;
               end;
            elsif C.Last_Index = 4 then
               declare
                  A : constant Cells.Vector := Args (C (3));
               begin
                  if A.Length = 1 and then All_Int (A) then
                     declare
                        R : constant Fields_Result := Civil_From_Epoch (To_Int (A (1)));
                        E : constant Cells.Vector := Args (C (4));
                     begin
                        if C (4) = "rejected" then
                           Assert (R.Status.State = Failed, C (1));
                        else
                           for I in 1 .. 6 loop
                              Assert (R.Value (I) = To_Int (E (I)), C (1));
                           end loop;
                        end if;
                        Replayed := Replayed + 1;
                     end;
                  end if;
               end;
            end if;
         end;
      end loop;
   end Epoch_Rows;

   --  Edge cases of the module: month ends, leap days, ranges.
   procedure Edge_Cases (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Is_Leap_Year (2000) and then Is_Leap_Year (0) and then Is_Leap_Year (-4)
              and then not Is_Leap_Year (1900) and then not Is_Leap_Year (-100)
              and then Is_Leap_Year (-400), "leap");
      Assert (Day_Number (1, 1, 1).Value = 1, "day number 1");
      for N in -800_000 .. 4_000_000 loop
         if N mod 997 = 0 then
            declare
               D : constant Triple_Result := Date_Of_Day_Number (Int (N));
            begin
               Assert (Day_Number (D.A, D.B, D.C).Value = Int (N), "round trip");
            end;
         end if;
      end loop;
      Assert (Weekday (1970, 1, 1).Value = 4 and then Weekday (2040, 2, 29).Value = 3
              and then Weekday (0, 1, 1).Value = 7 and then Weekday (-1, 1, 1).Value = 6, "weekday");
      Assert (Epoch_Seconds (2040, 2, 29, 12, 34, 56).Value = 2_214_131_696, "epoch leap day");
      Assert (Civil_From_Epoch (-1).Value = [1969, 12, 31, 23, 59, 59], "epoch minus one");
      Assert (Expand_Short_Year (0, 2040).Value = 2000 and then Expand_Short_Year (51, 2040).Value = 1951
              and then Expand_Short_Year (50, 2040).Value = 2050, "short year");
      Assert (Day_Of_Year (2040, 3, 1).Value = 61, "day of year");
      Assert (Date_Of_Ordinal (2040, 60).B = 29 and then Date_Of_Ordinal (2039, 365).A = 12, "ordinal");
      Assert (Nth_Weekday (2040, 1, 3, 2).C = 1 and then Nth_Weekday (2040, -1, 4, 2).C = 23
              and then not Nth_Weekday (2040, 5, 4, 2).Found
              and then Nth_Weekday_In_Year (2041, 53, 2).B = 12 and then Nth_Weekday_In_Year (2041, 53, 2).C = 31
              and then Nth_Weekday_In_Year (9999, -1, 5).C = 31
              and then not Nth_Weekday_In_Year (2040, Int'Last, 1).Found, "nth weekday");
      Assert (Is_Valid_Date_Time (9999, 12, 31, 24, 0, 0) and then not Is_Valid_Date_Time (2039, 2, 29, 0, 0, 0)
              and then not Is_Valid_Clock (24, 0, 1), "valid");
      Assert (Days_In_All_Months (2040) = [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31], "all months");
   end Edge_Cases;

   --  One invalid input for each function: a failed result with the argument name, no exception.
   procedure Invalid_Inputs (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Bad (R : Result; Name, Kind : String) is
      begin
         Assert (R.State = Failed and then Argument_Name (R) = Name and then Reason_Text (R) = Kind, Name);
      end Bad;
   begin
      Bad (Days_In_Month (2040, 13).Status, "month", "SetInvalidArguments");
      Bad (Days_In_Month (2040, Int'First).Status, "month", "SetInvalidArguments");
      Bad (Expand_Short_Year (100, 2040).Status, "two_digits", "SetInvalidArguments");
      Bad (Expand_Short_Year (1, Int'Last).Status, "current_year", "SetInvalidArguments");
      Bad (Day_Number (2039, 2, 29).Status, "date", "SetInvalidDate");
      Bad (Day_Number (Int'Last, 1, 1).Status, "date", "SetInvalidDate");
      Bad (Date_Of_Day_Number (Int'Last).Status, "number", "SetInvalidArguments");
      Bad (Weekday (2040, 4, 31).Status, "date", "SetInvalidDate");
      Bad (Epoch_Seconds (2040, 1, 1, 25, 0, 0).Status, "time", "SetInvalidTimeArgument");
      Bad (Epoch_Seconds (10_000, 1, 1, 0, 0, 0).Status, "year", "SetInvalidDate");
      Bad (Civil_From_Epoch (Int'Last).Status, "seconds", "SetInvalidArguments");
      Bad (Day_Of_Year (2039, 2, 29).Status, "date", "SetInvalidDate");
      Bad (Date_Of_Ordinal (2040, 367).Status, "ordinal", "SetInvalidArguments");
      Bad (Date_Of_Ordinal (Int'Last, 1).Status, "ordinal", "SetInvalidArguments");
      Bad (Nth_Weekday (2041, 0, 3, 5).Status, "arguments", "SetInvalidArguments");
      Bad (Nth_Weekday (2041, 1, 2, 13).Status, "month", "SetInvalidArguments");
      Bad (Nth_Weekday_In_Year (10_000, 1, 2).Status, "arguments", "SetInvalidArguments");
      Assert (not Is_Valid_Date_Time (Int'Last, Int'First, Int'Last, 0, 0, 0), "valid date time, bad input");
      Assert (not Is_Valid_Clock (-1, 0, 0), "valid clock, bad input");
      Assert (Days_In_Year (Int'Last) in 365 .. 366 and then not Is_Leap_Year (Int'First + 1), "year, extreme");
   end Invalid_Inputs;

   --  Rows of the form "case | profile | function | arguments | value" (profile calendar or text with
   --  numeric arguments) and the validation tables "case | fields | outcome".
   procedure Function_Row (C : Cells.Vector) is
      Raw : constant Cells.Vector := Args (C (4));
      Text_Profile : constant Boolean := C (2) = "text";
      A : Cells.Vector := Raw;
      F : constant String := C (3);
      Rejected : constant Boolean := C (5) = "rejected";
      V : Cells.Vector;
      Int_Out : Int := 0;
      Got : Int_Result;
      Done : Boolean := True;
   begin
      if (C (2) /= "calendar" and then not Text_Profile) or else not All_Int (Raw) then
         return;
      end if;
      --  The text profile gives the month first: bring the fields to the order year, month, day.
      if Text_Profile and then F /= "date-of-ordinal" and then F /= "days-in-year" then
         if F = "days-in-month" and then A.Length = 2 then
            A.Replace_Element (1, Raw (2));
            A.Replace_Element (2, Raw (1));
         elsif (A.Length = 3 or else A.Length = 6)
           and then (F = "day-number" or else F = "weekday" or else F = "day-of-year" or else F = "epoch-seconds")
         then
            A.Replace_Element (1, Raw (3));
            A.Replace_Element (2, Raw (1));
            A.Replace_Element (3, Raw (2));
         else
            return;
         end if;
      end if;
      if not Rejected then
         V := Args (C (5));
         if V.Is_Empty or else not All_Int (V) then
            return;
         end if;
         Int_Out := To_Int (V (1));
      end if;
      if F = "date-of-ordinal" and then A.Length = 2 then
         declare
            R : constant Triple_Result := Date_Of_Ordinal (To_Int (A (1)), To_Int (A (2)));
         begin
            if Rejected then
               Assert (R.Status.State = Failed, C (1));
            else
               Assert (R.Status.State = Ok and then V.Length >= 3 and then R.A = To_Int (V (2))
                       and then R.B = To_Int (V (3)), C (1));
            end if;
         end;
      elsif F = "day-number" and then A.Length = 1 and then not Rejected then
         declare
            R : constant Triple_Result := Date_Of_Day_Number (To_Int (A (1)));
         begin
            Assert (V.Length = 3 and then R.A = To_Int (V (1)) and then R.B = To_Int (V (2))
                    and then R.C = To_Int (V (3)), C (1));
         end;
      else
         if F = "day-number" and then A.Length = 3 then
            Got := Day_Number (To_Int (A (1)), To_Int (A (2)), To_Int (A (3)));
         elsif F = "weekday" and then A.Length = 3 then
            Got := Weekday (To_Int (A (1)), To_Int (A (2)), To_Int (A (3)));
         elsif F = "day-of-year" and then A.Length = 3 then
            Got := Day_Of_Year (To_Int (A (1)), To_Int (A (2)), To_Int (A (3)));
         elsif F = "days-in-month" and then A.Length = 2 then
            Got := Days_In_Month (To_Int (A (1)), To_Int (A (2)));
         elsif F = "days-in-year" and then A.Length = 1 then
            Got := (Status => Success, Value => Int (Days_In_Year (To_Int (A (1)))));
         elsif F = "epoch-seconds" and then A.Length = 6 then
            Got := Epoch_Seconds (To_Int (A (1)), To_Int (A (2)), To_Int (A (3)), To_Int (A (4)),
                                  To_Int (A (5)), To_Int (A (6)));
         else
            Done := False;
         end if;
         if Done then
            if Rejected then
               Assert (Got.Status.State = Failed, C (1));
            else
               Assert (Got.Status.State = Ok and then Got.Value = Int_Out and then V.Length = 1, C (1));
            end if;
         end if;
      end if;
      if Done then
         Replayed := Replayed + 1;
      end if;
   end Function_Row;

   procedure Validation_Row (C : Cells.Vector) is
      A : constant Cells.Vector := Args (C (2));
   begin
      if (C (3) /= "valid" and then C (3) /= "invalid") or else not All_Int (A) then
         return;
      end if;
      if A.Length = 6 then
         Assert (Is_Valid_Date_Time (To_Int (A (1)), To_Int (A (2)), To_Int (A (3)), To_Int (A (4)),
                                     To_Int (A (5)), To_Int (A (6))) = (C (3) = "valid"), C (1));
         Replayed := Replayed + 1;
      elsif A.Length = 3 then
         Assert (Is_Valid_Clock (To_Int (A (1)), To_Int (A (2)), To_Int (A (3))) = (C (3) = "valid"), C (1));
         Replayed := Replayed + 1;
      end if;
   end Validation_Row;

   procedure Function_Rows (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Files : constant Cells.Vector := Split
        ("calendar/calendar.feature,calendar/calendar-edges.feature,calendar/calendar-positions.feature,"
         & "calendar/calendar-settings.feature,calendar/calendar-validation.feature,"
         & "calendar-checks/date-validation.feature,calendar-checks/edge-validation.feature,"
         & "calendar-checks/input-shapes.feature,calendar-checks/time-validation.feature,"
         & "nth-weekdays/month-occurrences.feature,nth-weekdays/year-occurrences.feature,"
         & "calendar-lengths/edge-lengths.feature", ',');
   begin
      for Path of Files loop
         for Line of Rows (Path) loop
            declare
               C : constant Cells.Vector := Row_Cells (Line);
            begin
               if not Is_Header (C) then
                  if C.Last_Index = 5 then
                     Function_Row (C);
                  elsif C.Last_Index = 3 then
                     Validation_Row (C);
                  end if;
               end if;
            end;
         end loop;
      end loop;
   end Function_Rows;

   --  Numbers that follow the key "value": in a JSON text, in order, starting at From.
   function Json_Values (S : String; From : Positive) return Cells.Vector is
      V   : Cells.Vector;
      Key : constant String := """value"":";
      I   : Natural := From;
   begin
      while I + Key'Length <= S'Last loop
         if S (I .. I + Key'Length - 1) = Key then
            declare
               J : constant Positive := I + Key'Length;
               K : Positive := J;
            begin
               while K <= S'Last and then (S (K) in '0' .. '9' or else S (K) = '-') loop
                  K := K + 1;
               end loop;
               if K > J then
                  V.Append (S (J .. K - 1));
               end if;
               I := K;
            end;
         else
            I := I + 1;
         end if;
      end loop;
      return V;
   end Json_Values;

   procedure Leap_And_Nth_Rows (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Leap_Count : Natural := 0;
      Files : constant Cells.Vector := Split
        ("leap-years/gregorian-cycle.feature,leap-years/short-years.feature,leap-years/invalid-and-outside.feature", ',');
   begin
      for Path of Files loop
         for Line of Rows (Path) loop
            declare
               C : constant Cells.Vector := Row_Cells (Line);
            begin
               if not Is_Header (C) and then C.Last_Index = 4 and then Is_Int (C (3))
                 and then (C (4) = "leap" or else C (4) = "common")
               then
                  Assert (Is_Leap_Year (To_Int (C (3))) = (C (4) = "leap"), C (1));
                  Replayed := Replayed + 1;
               end if;
            end;
         end loop;
      end loop;
      for Y in 2000 .. 2399 loop
         if Is_Leap_Year (Int (Y)) then
            Leap_Count := Leap_Count + 1;
         end if;
      end loop;
      Assert (Leap_Count = 97, "97 leap years in 2000 .. 2399");
      Replayed := Replayed + 1;
      for Path of Split ("nth-weekdays/month-occurrences.feature,nth-weekdays/year-occurrences.feature,"
                         & "nth-weekdays/edge-occurrences.feature,nth-weekdays/no-match-boundaries.feature", ',') loop
         for Line of Rows (Path) loop
            declare
               C : constant Cells.Vector := Row_Cells (Line);
            begin
               if not Is_Header (C) and then C.Last_Index = 3
                 and then Ada.Strings.Fixed.Index (C (3), """status"":""completed""") > 0
                 and then Ada.Strings.Fixed.Index (C (3), "ordered-date-fields") > 0
               then
                  declare
                     Text : constant String := C (2);
                     Req : constant Cells.Vector := Json_Values (Text, Text'First);
                     Pos : constant Natural := Ada.Strings.Fixed.Index (C (3), """fields"":[");
                     Reply : constant String := C (3);
                     Exp : constant Cells.Vector := Json_Values (Reply, Pos);
                  begin
                     if Req.Length in 3 .. 4 and then Exp.Length = 3 then
                        declare
                           R : constant Triple_Result :=
                             (if Req.Length = 4
                              then Nth_Weekday (To_Int (Req (1)), To_Int (Req (2)), To_Int (Req (3)), To_Int (Req (4)))
                              else Nth_Weekday_In_Year (To_Int (Req (1)), To_Int (Req (2)), To_Int (Req (3))));
                        begin
                           Assert (R.Status.State = Ok and then R.Found and then R.A = To_Int (Exp (1))
                                   and then R.B = To_Int (Exp (2)) and then R.C = To_Int (Exp (3)), C (1));
                           Replayed := Replayed + 1;
                        end;
                     end if;
                  end;
               end if;
            end;
         end loop;
      end loop;
   end Leap_And_Nth_Rows;

   procedure Ordinal_Rows (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      for Path of Split ("year-day-conversions/forward.feature,year-day-conversions/inverse.feature,"
                         & "year-day-conversions/edges.feature", ',') loop
         for Line of Rows (Path) loop
            declare
               C : constant Cells.Vector := Row_Cells (Line);
            begin
               if Is_Header (C) then
                  null;
               elsif C.Last_Index = 4 and then Is_Int (C (4)) and then All_Int (Args (C (3)))
                 and then Args (C (3)).Length = 3
               then
                  declare
                     A : constant Cells.Vector := Args (C (3));
                     R : constant Int_Result := Day_Of_Year (To_Int (A (1)), To_Int (A (2)), To_Int (A (3)));
                  begin
                     Assert (R.Status.State = Ok and then R.Value = To_Int (C (4)), C (1));
                     Replayed := Replayed + 1;
                  end;
               elsif C.Last_Index = 5 and then Is_Int (C (3)) and then Is_Int (C (4))
                 and then All_Int (Args (C (5))) and then Args (C (5)).Length >= 3
               then
                  declare
                     E : constant Cells.Vector := Args (C (5));
                     R : constant Triple_Result := Date_Of_Ordinal (To_Int (C (3)), To_Int (C (4)));
                  begin
                     Assert (R.Status.State = Ok and then R.A = To_Int (E (2)) and then R.B = To_Int (E (3)), C (1));
                     Replayed := Replayed + 1;
                  end;
               end if;
            end;
         end loop;
      end loop;
   end Ordinal_Rows;

   --  The integer that follows "key": in a JSON text; Found is False when the key is missing or not a number.
   procedure Json_Number (S, Key : String; Value : out Int; Found : out Boolean; Count : out Natural) is
      Pat : constant String := """" & Key & """:";
      I   : Natural := 1;
   begin
      Value := 0;
      Found := False;
      Count := 0;
      while I + Pat'Length <= S'Last loop
         if S (I .. I + Pat'Length - 1) = Pat then
            Count := Count + 1;
            declare
               J : constant Positive := I + Pat'Length;
               K : Positive := J;
            begin
               while K <= S'Last and then (S (K) in '0' .. '9' or else S (K) = '-') loop
                  K := K + 1;
               end loop;
               if K > J and then Count = 1 and then (K > S'Last or else S (K) in ',' | '}' | ']') then
                  Value := Int'Value (S (J .. K - 1));
                  Found := True;
               end if;
            end;
         end if;
         I := I + 1;
      end loop;
   end Json_Number;

   procedure Weekday_Json_Rows (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      for Path of Split ("weekdays/weekdays.feature,weekdays/gregorian-boundaries.feature,"
                         & "weekdays/invalid-and-short-years.feature", ',') loop
         for Line of Rows (Path) loop
            declare
               C : constant Cells.Vector := Row_Cells (Line);
            begin
               if not Is_Header (C) and then C.Last_Index = 4 then
                  declare
                     Req   : constant String := C (3);
                     Reply : constant String := C (4);
                     Y, M, D, W : Int;
                     FY, FM, FD, FW : Boolean;
                     N1, N2, N3, N4 : Natural;
                  begin
                     Json_Number (Req, "year", Y, FY, N1);
                     Json_Number (Req, "month", M, FM, N2);
                     Json_Number (Req, "day", D, FD, N3);
                     Json_Number (Reply, "weekday", W, FW, N4);
                     if Ada.Strings.Fixed.Index (Req, "three named date fields") > 0
                       and then Ada.Strings.Fixed.Index (Req, ".") = 0
                       and then Json_Values (Req, Req'First).Length = 3
                     then
                        declare
                           V : constant Cells.Vector := Json_Values (Req, Req'First);
                           R : constant Int_Result := Weekday (To_Int (V (1)), To_Int (V (2)), To_Int (V (3)));
                        begin
                           if Ada.Strings.Fixed.Index (Reply, """rejected""") > 0 then
                              Assert (R.Status.State = Failed, C (1));
                              Replayed := Replayed + 1;
                           elsif FW then
                              Assert (R.Status.State = Ok and then R.Value = W, C (1));
                              Replayed := Replayed + 1;
                           end if;
                        end;
                     elsif FY and then FM and then FD and then FW and then N1 = 1 and then N4 = 1
                       and then Ada.Strings.Fixed.Index (Reply, """completed""") > 0
                     then
                        declare
                           R : constant Int_Result := Weekday (Y, M, D);
                        begin
                           Assert (R.Status.State = Ok and then R.Value = W, C (1));
                           Replayed := Replayed + 1;
                        end;
                     end if;
                  end;
               end if;
            end;
         end loop;
      end loop;
   end Weekday_Json_Rows;

   procedure Replay_Count (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Replayed >= 300, "replayed scenarios:" & Replayed'Image);
   end Replay_Count;

   --  The coverage test: each function of docs/language-surface.md is in ada/src, or the page
   --  ada/README.md names it (or its module) with a reason. "not written yet" is no reason.
   function Slurp (Path : String) return String is
      F : Ada.Text_IO.File_Type;
      Text : String (1 .. 400_000);
      Last : Natural := 0;
   begin
      begin
         Ada.Text_IO.Open (F, Ada.Text_IO.In_File, Path);
      exception
         when Ada.Text_IO.Name_Error =>
            Ada.Text_IO.Open (F, Ada.Text_IO.In_File, "../" & Path);
      end;
      while not Ada.Text_IO.End_Of_File (F) loop
         declare
            L : constant String := Ada.Text_IO.Get_Line (F);
         begin
            Text (Last + 1 .. Last + L'Length + 1) := L & Ada.Characters.Latin_1.LF;
            Last := Last + L'Length + 1;
         end;
      end loop;
      Ada.Text_IO.Close (F);
      return Text (1 .. Last);
   end Slurp;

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

   function Has (Text, Part : String) return Boolean is (Ada.Strings.Fixed.Index (Text, Part) > 0);

   procedure Coverage (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Surface : constant Cells.Vector := Split (Slurp ("docs/language-surface.md"), Ada.Characters.Latin_1.LF);
      Readme  : constant String := Lower (Slurp ("ada/README.md"));
      Source  : constant String := Lower (Slurp ("ada/src/ricemath_datelogic-calendar.ads"));
      Week_Source : constant String := Lower (Slurp ("ada/src/ricemath_datelogic-week.ads"));
      Supplied_Source : constant String := Lower (Slurp ("ada/src/ricemath_datelogic-supplied.ads"));
      Arith_Source : constant String := Lower (Slurp ("ada/src/ricemath_datelogic-arithmetic.ads"));
      Seen    : Natural := 0;
      LF      : constant Character := Ada.Characters.Latin_1.LF;
      --  The list of the open modules: one module on one line, in alphabetical order.
      Open_Modules : constant String :=
        "business" & LF &
        "business_arith" & LF &
        "compare" & LF &
        "config" & LF &
        "date_set" & LF &
        "edge_calendar" & LF &
        "encoding" & LF &
        "error" & LF &
        "events" & LF &
        "format" & LF &
        "interval" & LF &
        "language" & LF &
        "lifecycle" & LF &
        "navigation" & LF &
        "one_call" & LF &
        "parse" & LF &
        "parse_text" & LF &
        "partial" & LF &
        "pattern" & LF &
        "recurrence" & LF &
        "serialized" & LF &
        "settings" & LF &
        "text_session" & LF &
        "value" & LF &
        "working" & LF &
        "zone_events";
      Open : constant Cells.Vector := Split (Open_Modules, LF);
      function Is_Open (M : String) return Boolean is
        (for some O of Open => O = M);
   begin
      for I in Open.First_Index + 1 .. Open.Last_Index loop
         Assert (Open (I - 1) < Open (I), "open list not in alphabetical order: " & Open (I));
      end loop;
      for O of Open loop
         Assert (Has (Readme, "module `" & O & "`: open"), "README does not list open module " & O);
         Assert (not Ada.Directories.Exists ("ada/src/ricemath_datelogic-" & O & ".ads")
                 and then not Ada.Directories.Exists ("src/ricemath_datelogic-" & O & ".ads"),
                 "module of the open list is complete: " & O);
      end loop;
      Assert (not Has (Readme, "not written yet"), "README: 'not written yet' is no reason");
      for L of Surface loop
         if Starts (L, "| `") then
            declare
               Path  : constant String := L (L'First + 3 .. Ada.Strings.Fixed.Index (L (L'First + 3 .. L'Last), "`") - 1);
               Colon : constant Natural := Ada.Strings.Fixed.Index (Path, "::");
               Modul : constant String := Path (Path'First .. Colon - 1);
               Name  : constant String := Path (Ada.Strings.Fixed.Index (Path, "::", Ada.Strings.Backward) + 2 .. Path'Last);
            begin
               Seen := Seen + 1;
               if Modul = "calendar" then
                  Assert (Has (Source, " " & Lower (Name) & " ") or else Has (Source, " " & Lower (Name) & ";")
                          or else Has (Source, " " & Lower (Name) & "_in_year"), "calendar function missing: " & Path);
               elsif Modul = "week" then
                  --  parse is Parse_Rule and new is Make_Rules; the other names are the same.
                  declare
                     Ada_Name : constant String :=
                       (if Name = "parse" then "parse_rule" elsif Name = "new" then "make_rules" else Lower (Name));
                  begin
                     Assert (Has (Week_Source, Ada_Name), "week function missing: " & Path);
                  end;
               elsif Modul = "arithmetic" and then
                 (Name = "from_name" or else Name = "check_size" or else Name = "range_interrupts" or else Name = "add_fields")
               then
                  Assert (Has (Arith_Source, " " & Lower (Name)), "arithmetic function missing: " & Path);
               elsif Modul = "supplied" and then Name /= "parse_pattern" then
                  Assert (Has (Supplied_Source, " " & Lower (Name) & " "), "supplied function missing: " & Path);
               elsif Modul = "supplied" or else Modul = "offset_text" or else Modul = "relative_span" then
                  Assert (Has (Readme, "`" & Lower (Name) & "`"), "README gives no reason for " & Path);
               elsif Modul = "arithmetic" then
                  Assert (Has (Readme, "`" & Lower (Name) & "`"), "README gives no reason for " & Path);
               else
                  Assert (Is_Open (Modul), "module not in the open list and not written: " & Modul);
               end if;
            end;
         end if;
      end loop;
      Assert (Seen > 250, "rows read from the surface page:" & Seen'Image);
   end Coverage;

   overriding procedure Register_Tests (T : in out Calendar_Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Month_Length_Rows'Access, "scenarios: month and year lengths");
      Register_Routine (T, Unusual_Rows'Access, "scenarios: unusual arguments");
      Register_Routine (T, Epoch_Rows'Access, "scenarios: epoch");
      Register_Routine (T, Function_Rows'Access, "scenarios: function and validation tables");
      Register_Routine (T, Leap_And_Nth_Rows'Access, "scenarios: leap years and nth weekdays");
      Register_Routine (T, Ordinal_Rows'Access, "scenarios: ordinal conversions");
      Register_Routine (T, Weekday_Json_Rows'Access, "scenarios: weekdays");
      Register_Routine (T, Replay_Count'Access, "scenario count");
      Register_Routine (T, Edge_Cases'Access, "calendar edge cases");
      Register_Routine (T, Invalid_Inputs'Access, "calendar invalid inputs");
      Register_Routine (T, Coverage'Access, "language surface coverage");
   end Register_Tests;

   overriding function Name (T : Calendar_Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("calendar");
   end Name;
end Test_Calendar;
