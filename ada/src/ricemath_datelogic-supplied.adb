with Ada.Strings.Fixed;

package body Ricemath_Datelogic.Supplied is

   function Is_Space (C : Character) return Boolean is
     (C = ' ' or else C in Character'Val (9) .. Character'Val (13));

   function All_Digits (S : String) return Boolean is
     (S'Length > 0 and then (for all C of S => C in '0' .. '9'));

   function Has_Char (S : String; C : Character) return Boolean is
     (Ada.Strings.Fixed.Index (S, String'[1 => C]) > 0);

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

   function Trim (S : String) return String is
      First : Positive := S'First;
      Last  : Natural := S'Last;
   begin
      while First <= Last and then Is_Space (S (First)) loop
         First := First + 1;
      end loop;
      while Last >= First and then Is_Space (S (Last)) loop
         Last := Last - 1;
      end loop;
      return S (First .. Last);
   end Trim;

   function Starts (S, Prefix : String) return Boolean is
     (S'Length >= Prefix'Length and then S (S'First .. S'First + Prefix'Length - 1) = Prefix);

   function Date_Text_Flags (Text : String) return Date_Flags_Result is
      T : constant String := Trim (Text);
      R : Date_Flags_Result;
   begin
      if Has_Char (T, 'W') or else Has_Char (T, 'w') or else Starts (T, "---") then
         return R;
      end if;
      if Starts (T, "--") then
         if not Has_Char (T (T'First + 2 .. T'Last), '-') then
            R.Value := [True, False];
         end if;
         return R;
      end if;
      if T'Length > 0 and then (for all C of T => C in '0' .. '9' or else C = '-') then
         declare
            Dashes     : constant Natural := Ada.Strings.Fixed.Count (T, "-");
            First_Dash : constant Natural := Ada.Strings.Fixed.Index (T, "-");
         begin
            if Dashes = 0 then
               if T'Length = 4 then
                  R.Value := [False, False];
               end if;
            elsif Dashes = 1 then
               --  Two parts: the second part has three digits (ordinal day) or not.
               if T'Last - First_Dash /= 3 then
                  R.Value := [True, False];
               end if;
            end if;
         end;
      end if;
      return R;
   end Date_Text_Flags;

   function Time_Text_Flags (Text : String) return Time_Flags_Result is
      R : Time_Flags_Result;
      Max_Chunks : constant := 256;
      type Span is record
         First, Last : Natural;
      end record;
      Chunks : array (1 .. Max_Chunks) of Span;
      Count  : Natural := 0;
      I      : Natural := Text'First;
   begin
      --  Split on white space (as Rust split_whitespace); chunks past the table size are not read.
      while I <= Text'Last loop
         if Is_Space (Text (I)) then
            I := I + 1;
         else
            declare
               S : constant Natural := I;
            begin
               while I <= Text'Last and then not Is_Space (Text (I)) loop
                  I := I + 1;
               end loop;
               if Count < Max_Chunks then
                  Count := Count + 1;
                  Chunks (Count) := (S, I - 1);
               end if;
            end;
         end if;
      end loop;

      for K in 1 .. Count loop
         declare
            Chunk : constant String := Text (Chunks (K).First .. Chunks (K).Last);
            Low   : constant String := Lower (Chunk);
            At_T  : constant Natural := Ada.Strings.Fixed.Index (Chunk, "T");
            Clock : constant String :=
              (if At_T > 0 and then Has_Char (Chunk, ':') then Chunk (At_T + 1 .. Chunk'Last) else Chunk);
         begin
            if Low = "noon" or else Low = "midnight" then
               return R;
            end if;
            if Has_Char (Clock, ':') then
               declare
                  Stop  : Natural := Clock'Last + 1;
                  Parts : Natural := 1;
               begin
                  for P in Clock'Range loop
                     if not (Clock (P) in '0' .. '9' or else Clock (P) = ':') then
                        Stop := P;
                        exit;
                     end if;
                  end loop;
                  for P in Clock'First .. Stop - 1 loop
                     if Clock (P) = ':' then
                        Parts := Parts + 1;
                     end if;
                  end loop;
                  if Stop <= Clock'Last and then (Clock (Stop) = '.' or else Clock (Stop) = ',') then
                     return R;
                  end if;
                  R.Value := [True, True, Parts >= 3];
                  return R;
               end;
            end if;
         end;
      end loop;

      for K in 1 .. Count loop
         declare
            Low  : constant String := Lower (Text (Chunks (K).First .. Chunks (K).Last));
            Last : Natural := Low'Last;
         begin
            while Last >= Low'First + 1
              and then (Low (Last - 1 .. Last) = "am" or else Low (Last - 1 .. Last) = "pm")
            loop
               Last := Last - 2;
            end loop;
            declare
               Digits_Part : constant String := Low (Low'First .. Last);
            begin
               if All_Digits (Digits_Part) and then Digits_Part'Length <= 2
                 and then (Digits_Part'Length /= Low'Length or else Count > 1)
               then
                  R.Value := [True, False, False];
                  return R;
               end if;
            end;
         end;
      end loop;

      if Count = 1 then
         declare
            Only : constant String := Text (Chunks (1).First .. Chunks (1).Last);
         begin
            if All_Digits (Only) then
               case Only'Length is
                  when 2 => R.Value := [True, False, False];
                  when 4 => R.Value := [True, True, False];
                  when others => null;
               end case;
            end if;
         end;
      end if;
      return R;
   end Time_Text_Flags;

end Ricemath_Datelogic.Supplied;
