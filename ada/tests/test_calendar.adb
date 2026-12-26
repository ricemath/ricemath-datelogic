with Ada.Characters.Latin_1;
with Ada.Containers.Indefinite_Vectors;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Datelogic.Calendar;

package body Test_Calendar is
   use AUnit.Assertions;
   use Ricemath_Datelogic;
   use Ricemath_Datelogic.Calendar;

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

   function Open_Feature (Path : String) return Ada.Text_IO.File_Type is
      F : Ada.Text_IO.File_Type;
   begin
      begin
         Ada.Text_IO.Open (F, Ada.Text_IO.In_File, "../spec/features/" & Path);
      exception
         when Ada.Text_IO.Name_Error =>
            Ada.Text_IO.Open (F, Ada.Text_IO.In_File, "../../spec/features/" & Path);
      end;
      return F;
   end Open_Feature;

   --  Table rows of a feature file (not the headers: a header starts with a lower-case word).
   function Rows (Path : String) return Cells.Vector is
      F : Ada.Text_IO.File_Type := Open_Feature (Path);
      V : Cells.Vector;
   begin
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

   procedure Replay_Count (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Replayed >= 150, "replayed scenarios:" & Replayed'Image);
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
      Seen    : Natural := 0;
   begin
      Assert (not Has (Readme, "not written yet"), "README: 'not written yet' is no reason");
      for L of Surface loop
         if Starts (L, "| `") then
            declare
               Path  : constant String := L (L'First + 3 .. L'First + 2 + Ada.Strings.Fixed.Index (L (L'First + 3 .. L'Last), "`") - 1);
               Colon : constant Natural := Ada.Strings.Fixed.Index (Path, "::");
               Modul : constant String := Path (Path'First .. Colon - 1);
               Name  : constant String := Path (Ada.Strings.Fixed.Index (Path, "::", Ada.Strings.Backward) + 2 .. Path'Last);
            begin
               Seen := Seen + 1;
               if Modul = "calendar" then
                  Assert (Has (Source, " " & Lower (Name) & " ") or else Has (Source, " " & Lower (Name) & ";")
                          or else Has (Source, " " & Lower (Name) & "_in_year"), "calendar function missing: " & Path);
               else
                  --  Other modules: the page names the module with the reason, as a line "- module `x`: reason".
                  Assert (Has (Readme, "module `" & Lower (Modul) & "`"), "README does not name module " & Modul);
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
