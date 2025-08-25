    use std::io::stdin;
    #[derive(Debug)]
    enum Symbol{
        X,
        O,
        Empty
    }
    fn main(){
        let mut board = vec![(0,-1),(1,-1),(2,-1),(3,-1),(4,-1),(5,-1),(6,-1),(7,-1),(8,-1)];
        println!("Welcome to Tic Tac Toe Game!!!!!!");
        let mut currentturn = 1;
        loop{
            println!("Current Board situation is");
            printboard(&board);
            let symbol  = match currentturn{
                0=> Symbol::O,
                1=> Symbol::X,
                _=> Symbol::Empty
            };
            println!("Current Turn is {:?}", symbol);
            let mut input = String::new();
            stdin().read_line(&mut input);

            let trimmed = input.trim();
            let userresult= trimmed.parse::<i32>();
            let mut userinput:i32 =match userresult{
                Ok(T) if T >= 0 && T < 9 =>  T,
                _ => {
                    println!("Invalid input, please enter a number 0–8.");
                    continue;
                }
            };
            if board[userinput as usize].1 != -1{
                println!("Cell already has value");
                continue;
            }
            board[userinput as usize].1 = currentturn;
            let result  = checkwinner(&board);
            if currentturn == 1{
                currentturn = 0;
            }else{
                currentturn=1;
            }
            match result{
                Some(t) => {
                    let won = match t {
                        1 => Symbol::X,
                        0 => Symbol::O,
                        _ => Symbol::Empty
                    };
                    println!("{:?} Won the Game ",symbol );
                    break;
                }
                _=>{
                    continue;
                }
            }






        }

    }
    fn checkwinner(board : &Vec<(i32,i32)>)->Option<i32>{
        let winning_combinations = vec![(0,1,2),(3,4,5),(6,7,8),(0,4,8),(2,4,6),(0,3,6),(1,4,7),(2,5,8)];
        for (a,b,c) in winning_combinations{
            if board[a as usize].1 != -1 && board[a as usize].1 == board[b as usize].1 && board[a as usize].1 == board[c as usize].1{
                return Some(board[a as usize].1);
            }
        }
        return None;
    }
    // 0 1 2
    // 3 4 5
    // 6 7 8
    fn printboard(board : &Vec<(i32,i32)>){
        let mut index = 0;
       for i in 0..3{
           for j in 0..3{
               let turn = board[index].1 ;
               let symbol = Symbol::O;
               let symbol =  match turn {
                   0 => Symbol::O,
                   1 => Symbol::X,
                   _ => Symbol::Empty
               };
               print!(" ");
               if turn == -1{
                   print!("{:?}|",board[index].0);
               }else{
                   print!("{:?}|", symbol);
               }
               print!(" ");
               index+=1;
           }
           println!();
       }
    }
